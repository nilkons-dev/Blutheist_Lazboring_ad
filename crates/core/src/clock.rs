//! Calendar and wall-clock helpers (no external date crate needed).
//!
//! Local time comes from the C library's `localtime_r`, which works correctly
//! on Android (bionic) and desktop Linux/macOS.

use serde::{Deserialize, Serialize};

pub const MONTHS_SHORT: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const MONTHS_LONG: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
pub const WEEKDAYS_LONG: [&str; 7] =
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// A calendar date in the proleptic Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Date {
    pub y: i32,
    pub m: u32,
    pub d: u32,
}

impl Date {
    pub fn new(y: i32, m: u32, d: u32) -> Self {
        Date { y, m, d }
    }

    /// Days since 1970-01-01.
    pub fn to_days(self) -> i64 {
        let (y, m, d) = (self.y as i64, self.m as i64, self.d as i64);
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(z: i64) -> Self {
        let z = z + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Date { y: (y + if m <= 2 { 1 } else { 0 }) as i32, m, d }
    }

    pub fn add_days(self, n: i64) -> Self {
        Date::from_days(self.to_days() + n)
    }

    pub fn days_until(self, other: Date) -> i64 {
        other.to_days() - self.to_days()
    }

    /// 0 = Sunday … 6 = Saturday.
    pub fn weekday(self) -> usize {
        (self.to_days() + 4).rem_euclid(7) as usize
    }

    pub fn weekday_name(self) -> &'static str {
        WEEKDAYS_LONG[self.weekday()]
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }

    pub fn parse_iso(s: &str) -> Option<Date> {
        let mut it = s.split('-');
        let y = it.next()?.parse().ok()?;
        let m: u32 = it.next()?.parse().ok()?;
        let d: u32 = it.next()?.parse().ok()?;
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        Some(Date { y, m, d })
    }

    /// "Oct 5, 2026"
    pub fn medium(self) -> String {
        format!("{} {}, {}", MONTHS_SHORT[(self.m - 1) as usize], self.d, self.y)
    }

    /// "Monday, Dec 14"
    pub fn weekday_short_month_day(self) -> String {
        format!("{}, {} {}", self.weekday_name(), MONTHS_SHORT[(self.m - 1) as usize], self.d)
    }

    pub fn month_long(self) -> &'static str {
        MONTHS_LONG[(self.m - 1) as usize]
    }
}

/// A local wall-clock instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    pub date: Date,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Now {
    pub fn new(date: Date, hour: u32, minute: u32, second: u32) -> Self {
        Now { date, hour, minute, second }
    }

    pub fn minutes_of_day(&self) -> u32 {
        self.hour * 60 + self.minute
    }

    /// Time left until local midnight as "HH:MM:SS".
    pub fn countdown_to_midnight(&self) -> String {
        let used = self.hour * 3600 + self.minute * 60 + self.second;
        let left = 86_400u32.saturating_sub(used);
        format!("{:02}:{:02}:{:02}", left / 3600, (left % 3600) / 60, left % 60)
    }

    pub fn greeting(&self) -> &'static str {
        match self.hour {
            0..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        }
    }
}

/// Current local time.
#[cfg(unix)]
pub fn now() -> Now {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        Now {
            date: Date { y: tm.tm_year + 1900, m: (tm.tm_mon + 1) as u32, d: tm.tm_mday as u32 },
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
            second: tm.tm_sec as u32,
        }
    }
}

#[cfg(not(unix))]
pub fn now() -> Now {
    // Fallback (UTC) for non-unix development hosts.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400) as u32;
    Now { date: Date::from_days(days), hour: rem / 3600, minute: (rem % 3600) / 60, second: rem % 60 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_roundtrip() {
        assert_eq!(Date::new(1970, 1, 1).to_days(), 0);
        for z in [-800_000i64, -1, 0, 1, 20_000, 20_800, 100_000] {
            assert_eq!(Date::from_days(z).to_days(), z);
        }
    }

    #[test]
    fn weekday_and_format() {
        let d = Date::new(2026, 12, 14);
        assert_eq!(d.weekday_name(), "Monday");
        assert_eq!(d.medium(), "Dec 14, 2026");
        assert_eq!(d.weekday_short_month_day(), "Monday, Dec 14");
        assert_eq!(Date::new(1970, 1, 1).weekday_name(), "Thursday");
    }

    #[test]
    fn add_days_crosses_month_and_leap() {
        assert_eq!(Date::new(2026, 10, 5).add_days(89).iso(), "2027-01-02");
        assert_eq!(Date::new(2028, 2, 28).add_days(1).iso(), "2028-02-29");
        assert_eq!(Date::parse_iso("2026-10-05"), Some(Date::new(2026, 10, 5)));
    }

    #[test]
    fn countdown() {
        let n = Now::new(Date::new(2026, 1, 1), 23, 59, 30);
        assert_eq!(n.countdown_to_midnight(), "00:00:30");
        assert_eq!(Now::new(Date::new(2026, 1, 1), 0, 0, 0).countdown_to_midnight(), "24:00:00");
    }
}
