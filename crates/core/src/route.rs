//! The day's GPS route: one small JSON file per day, kept only on the phone.
//! Each point says whether it was reached on foot or in a vehicle.
use crate::sensors::haversine_m;
use serde::{Deserialize, Serialize};
use std::{fmt::Write as _, fs, io, path::{Path, PathBuf}};

/// A silence this long together with this far is a hole in the line, not a path.
const GAP_MS: i64 = 30_000;
const GAP_M: f64 = 100.0;
/// Faster than this (about 200 km/h) is a GPS jump.
const MAX_SPEED: f64 = 55.0;
/// Fixes worse than this are ignored.
const MAX_ACCURACY: f64 = 25.0;
/// Shorter recordings are GPS noise and are not written.
const MIN_METRES: f64 = 20.0;
/// How far back a late vehicle decision may repaint the line.
const REPAINT_MS: i64 = 120_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
    /// Epoch milliseconds from the GPS fix.
    pub t: i64,
    /// True when the line must not be joined to the previous point.
    #[serde(default)]
    pub gap: bool,
    /// The piece of line ending here was travelled in a vehicle.
    #[serde(default)]
    pub vehicle: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Route {
    pub points: Vec<Point>,
}

fn metres_between(a: &Point, b: &Point) -> f64 {
    haversine_m(a.lat, a.lon, b.lat, b.lon)
}

impl Route {
    /// (on foot, in a vehicle) in metres. Holes in the line are not counted.
    pub fn metres(&self) -> (f64, f64) {
        self.points.windows(2).filter(|w| !w[1].gap).fold((0.0, 0.0), |(walk, ride), w| {
            let d = metres_between(&w[0], &w[1]);
            if w[1].vehicle { (walk, ride + d) } else { (walk + d, ride) }
        })
    }

    pub fn gaps(&self) -> usize {
        self.points.iter().filter(|p| p.gap).count()
    }

    pub fn worth_keeping(&self) -> bool {
        let (walk, ride) = self.metres();
        walk + ride >= MIN_METRES
    }

    /// SVG path commands (walking, vehicle) fitted into a `w` by `h` box, north up.
    pub fn paths(&self, w: f64, h: f64) -> (String, String) {
        let (mut walk, mut ride) = (String::new(), String::new());
        let Some(first) = self.points.first() else { return (walk, ride) };
        // Degrees of longitude are shorter than degrees of latitude.
        let shrink = first.lat.to_radians().cos().max(0.01);
        let xy = |p: &Point| (p.lon * shrink, -p.lat);
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for p in &self.points {
            let (x, y) = xy(p);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        // About 100 m at least, so that a tiny walk does not fill the whole box.
        let span_x = (x1 - x0).max(0.001);
        let span_y = (y1 - y0).max(0.001);
        let margin = 0.06 * w.min(h);
        let scale = ((w - 2.0 * margin) / span_x).min((h - 2.0 * margin) / span_y);
        let place = |p: &Point| {
            let (x, y) = xy(p);
            (w / 2.0 + (x - (x0 + x1) / 2.0) * scale, h / 2.0 + (y - (y0 + y1) / 2.0) * scale)
        };
        // Long routes are thinned for drawing; colour changes and holes are kept.
        let stride = self.points.len() / 1500 + 1;
        let mut from = first;
        let mut open = [false, false];
        for i in 1..self.points.len() {
            let p = &self.points[i];
            if p.gap {
                from = p;
                open = [false, false];
                continue;
            }
            let turns = self.points.get(i + 1).map_or(true, |n| n.gap || n.vehicle != p.vehicle);
            if !turns && i % stride != 0 {
                continue;
            }
            let k = p.vehicle as usize;
            let out = if p.vehicle { &mut ride } else { &mut walk };
            if !open[k] {
                let (x, y) = place(from);
                let _ = write!(out, "M {x:.1} {y:.1} ");
            }
            let (x, y) = place(p);
            let _ = write!(out, "L {x:.1} {y:.1} ");
            open = [false, false];
            open[k] = true;
            from = p;
        }
        (walk, ride)
    }
}

/// What the GPS has delivered since it was started, so that a missing line can be explained.
#[derive(Debug, Default, Clone)]
pub struct GpsStats {
    pub fixes: u32,
    /// Fixes accurate enough to be drawn.
    pub usable: u32,
    best: f64,
    last: f64,
    last_ms: i64,
}

impl GpsStats {
    pub fn note(&mut self, accuracy_m: f64, now_ms: i64) {
        self.best = if self.fixes == 0 { accuracy_m } else { self.best.min(accuracy_m) };
        self.fixes += 1;
        self.usable += (accuracy_m <= MAX_ACCURACY) as u32;
        self.last = accuracy_m;
        self.last_ms = now_ms;
    }

    /// One line for the route card.
    pub fn status(&self, now_ms: i64) -> String {
        if self.fixes == 0 {
            "GPS: waiting for the first signal. Stay under open sky.".into()
        } else if now_ms - self.last_ms > 10_000 {
            "GPS: signal lost".into()
        } else if self.last > MAX_ACCURACY {
            format!("GPS: weak signal (±{:.0} m), not drawn yet", self.last)
        } else {
            format!("GPS: ready (±{:.0} m). The line appears after 20 m.", self.last)
        }
    }

    pub fn report(&self, now_ms: i64) -> String {
        if self.fixes == 0 {
            return "GPS fixes received: 0".into();
        }
        format!("GPS fixes received: {}, usable: {}, best ±{:.0} m, last ±{:.0} m, {} s ago",
            self.fixes, self.usable, self.best, self.last, (now_ms - self.last_ms).max(0) / 1000)
    }
}

/// Records the route of the current day from GPS fixes.
#[derive(Debug, Default)]
pub struct Track {
    pub day: String,
    pub route: Route,
    /// Where the next distance is measured from.
    anchor: Option<(f64, f64, i64)>,
    /// The next point starts a new piece of line.
    broken: bool,
    saved_at: i64,
    unsaved: bool,
}

impl Track {
    /// Continue (or start) the route of `day`, writing the previous day first.
    pub fn open(&mut self, dir: &Path, day: &str) {
        if self.day == day {
            return;
        }
        self.flush(dir);
        let route = load(&file(dir, day)).unwrap_or_default();
        *self = Track { day: day.into(), route, broken: true, ..Default::default() };
    }

    /// Returns the metres travelled in a vehicle that this fix adds.
    pub fn on_fix(&mut self, lat: f64, lon: f64, accuracy_m: f64, t: i64, vehicle: bool) -> f64 {
        if accuracy_m > MAX_ACCURACY {
            return 0.0;
        }
        let point = Point { lat, lon, t, gap: false, vehicle };
        let Some((alat, alon, at)) = self.anchor else {
            // After a restart the first point never joins the old line.
            self.push(Point { gap: !self.route.points.is_empty(), ..point });
            return 0.0;
        };
        let d = haversine_m(alat, alon, lat, lon);
        // Movement smaller than the fix's own error is noise.
        if d < accuracy_m.max(if vehicle { 15.0 } else { 6.0 }) {
            return 0.0;
        }
        let secs = (t - at) as f64 / 1000.0;
        if secs <= 0.0 || d / secs > MAX_SPEED {
            self.anchor = Some((lat, lon, t));
            self.broken = true;
            return 0.0;
        }
        let gap = self.broken || (t - at > GAP_MS && d > GAP_M);
        // Standing a long while is not lost signal, so only a far jump breaks the line.
        self.push(Point { gap, ..point });
        if vehicle && !gap { d } else { 0.0 }
    }

    fn push(&mut self, p: Point) {
        self.anchor = Some((p.lat, p.lon, p.t));
        self.broken = false;
        self.unsaved = true;
        self.route.points.push(p);
    }

    /// Recording stops for a while: the next point must not join this line.
    pub fn interrupt(&mut self) {
        self.anchor = None;
    }

    /// The vehicle decision arrives late: repaint the end of the line to match.
    /// Returns the metres that have just become vehicle distance.
    pub fn repaint(&mut self, vehicle: bool) -> f64 {
        let Some(end) = self.route.points.last().map(|p| p.t) else { return 0.0 };
        let mut added = 0.0;
        for i in (1..self.route.points.len()).rev() {
            let (a, b) = (&self.route.points[i - 1], &self.route.points[i]);
            if b.gap || b.vehicle == vehicle || end - a.t > REPAINT_MS {
                break;
            }
            let d = metres_between(a, b);
            let speed = d / ((b.t - a.t) as f64 / 1000.0).max(0.001);
            // Into a vehicle: faster than walking. Out of it: at walking pace.
            if (vehicle && speed < 3.0) || (!vehicle && speed > 2.5) {
                break;
            }
            if vehicle {
                added += d;
            }
            self.route.points[i].vehicle = vehicle;
            self.unsaved = true;
        }
        added
    }

    /// True when the file should be rewritten: every 10 s, less often for long days.
    pub fn due(&mut self, wall_ms: i64) -> bool {
        let wait = 10_000 + self.route.points.len() as i64 * 2;
        self.unsaved && wall_ms - self.saved_at >= wait && {
            self.saved_at = wall_ms;
            true
        }
    }

    /// Write the route now if it changed.
    pub fn flush(&mut self, dir: &Path) {
        if self.unsaved && save(dir, &self.day, &self.route).is_ok() {
            self.unsaved = false;
        }
    }
}

pub fn file(dir: &Path, day: &str) -> PathBuf {
    dir.join(format!("{day}.json"))
}

/// Write (or rewrite) a day's file; routes too short to mean anything are skipped.
pub fn save(dir: &Path, day: &str, route: &Route) -> io::Result<()> {
    if day.is_empty() || !route.worth_keeping() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let path = file(dir, day);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string(route).map_err(io::Error::other)?)?;
    fs::rename(&tmp, path)
}

/// Days with a saved route, oldest first.
pub fn days(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .filter(|s| crate::clock::Date::parse_iso(s).is_some())
        .collect();
    all.sort();
    all
}

pub fn load(path: &Path) -> Option<Route> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gps_stats_explain_a_missing_line() {
        let mut g = GpsStats::default();
        assert!(g.status(0).contains("waiting"));
        g.note(48.0, 1000);
        assert!(g.status(2000).contains("weak signal (±48 m)"));
        g.note(9.0, 3000);
        assert!(g.status(4000).contains("ready"));
        assert!(g.status(20_000).contains("lost"));
        assert_eq!(g.report(5000), "GPS fixes received: 2, usable: 1, best ±9 m, last ±9 m, 2 s ago");
    }

    const M: f64 = 1.0 / 111_195.0; // one metre of latitude

    /// `n` fixes going north, `step` metres and `secs` apart.
    fn go(tr: &mut Track, start_m: f64, t: i64, n: i64, step: f64, secs: i64, vehicle: bool) -> f64 {
        (0..n)
            .map(|i| tr.on_fix(23.0 + (start_m + step * i as f64) * M, 90.0, 5.0, t + i * secs * 1000, vehicle))
            .sum()
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lz-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn walking_and_vehicle_parts_are_kept_apart() {
        let mut tr = Track::default();
        assert_eq!(go(&mut tr, 0.0, 0, 11, 10.0, 7, false), 0.0);
        let ride = go(&mut tr, 200.0, 80_000, 10, 100.0, 4, true); // 90 km/h
        let (walk, vehicle) = tr.route.metres();
        assert!((walk - 100.0).abs() < 1.0, "{walk}");
        assert!((vehicle - 1000.0).abs() < 1.0 && (ride - vehicle).abs() < 0.01, "{vehicle} {ride}");
        let (green, red) = tr.route.paths(1000.0, 600.0);
        assert!(green.starts_with("M ") && red.starts_with("M "));
        assert_eq!((green.matches('M').count(), red.matches('M').count()), (1, 1));
        // The red line begins where the green one ends.
        let end: Vec<&str> = green.split_whitespace().rev().take(2).collect();
        assert!(red.starts_with(&format!("M {} {} ", end[1], end[0])), "{green}\n{red}");
    }

    #[test]
    fn noise_and_jumps_are_not_drawn() {
        let mut tr = Track::default();
        tr.on_fix(23.0, 90.0, 80.0, 0, false); // poor fix
        assert!(tr.route.points.is_empty());
        go(&mut tr, 0.0, 1_000, 30, 0.1, 1, false); // jitter
        assert_eq!(tr.route.points.len(), 1);
        go(&mut tr, 0.0, 40_000, 5, 10.0, 7, false);
        tr.on_fix(23.1, 90.0, 5.0, 75_000, false); // 11 km in 7 s
        go(&mut tr, 50.0, 82_000, 5, 10.0, 7, false);
        assert_eq!(tr.route.gaps(), 1);
        assert!(tr.route.metres().0 < 100.0, "{:?}", tr.route.metres());
        assert_eq!(Route::default().paths(100.0, 100.0), (String::new(), String::new()));
    }

    #[test]
    fn late_vehicle_decision_repaints_both_ways() {
        let mut tr = Track::default();
        go(&mut tr, 0.0, 0, 5, 8.0, 6, false); // walked to the bus
        go(&mut tr, 80.0, 30_000, 8, 50.0, 4, false); // riding, not yet noticed
        let added = tr.repaint(true);
        assert!((added - 398.0).abs() < 3.0, "{added}");
        assert!((tr.route.metres().0 - 32.0).abs() < 1.0);
        go(&mut tr, 440.0, 70_000, 4, 8.0, 6, true); // off the bus, still marked
        assert_eq!(tr.repaint(false), 0.0);
        assert!((tr.route.metres().1 - 398.0).abs() < 25.0, "{:?}", tr.route.metres());
    }

    #[test]
    fn one_file_per_day_survives_a_restart() {
        let dir = temp("routes");
        let mut tr = Track::default();
        tr.open(&dir, "2026-12-23");
        go(&mut tr, 0.0, 0, 4, 10.0, 7, false);
        assert!(tr.due(50_000));
        assert!(!tr.due(51_000), "throttled");
        tr.flush(&dir);
        let mut again = Track::default();
        again.open(&dir, "2026-12-23");
        assert_eq!(again.route.points.len(), 4);
        go(&mut again, 40.0, 600_000, 3, 10.0, 7, false);
        assert_eq!(again.route.gaps(), 1, "no line across the time the app was dead");
        again.open(&dir, "2026-12-24");
        assert!(again.route.points.is_empty());
        assert_eq!(days(&dir), ["2026-12-23"]);
        assert_eq!(load(&file(&dir, "2026-12-23")).unwrap().points.len(), 7);
        let _ = fs::remove_dir_all(&dir);
    }
}
