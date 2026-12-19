//! Small text-formatting helpers shared by the UI layer.

/// Thousands separators: 10000 -> "10,000".
pub fn thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        out.push('-');
    }
    out.chars().rev().collect()
}

/// Minutes since midnight -> "6:30 AM".
pub fn time_12h(minutes: u32) -> String {
    let h = (minutes / 60) % 24;
    let h12 = (h + 11) % 12 + 1;
    format!("{}:{:02} {}", h12, minutes % 60, if h < 12 { "AM" } else { "PM" })
}

/// Minutes since midnight -> "18:00".
pub fn time_24h(minutes: u32) -> String {
    format!("{:02}:{:02}", (minutes / 60) % 24, minutes % 60)
}

/// "HH:MM" -> minutes since midnight. Non-time text such as "All day" yields None.
pub fn parse_hm(s: &str) -> Option<u32> {
    let (h, m) = s.split_once(':')?;
    let (h, m): (u32, u32) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Plain text initial for avatars.
pub fn initial(name: &str) -> String {
    name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()
}

/// Weight for display: at most one decimal, no trailing ".0" (82.5 -> "82.5", 80.0 -> "80").
pub fn weight(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-9 { format!("{}", r as i64) } else { format!("{:.1}", r) }
}

/// "barbell bench press" -> "Barbell Bench Press"; keeps hyphenated words ("push-up" -> "Push-Up").
pub fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            w.split('-')
                .map(|p| {
                    let mut c = p.chars();
                    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
                })
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_and_title_text() {
        assert_eq!(weight(80.0), "80");
        assert_eq!(weight(82.5), "82.5");
        assert_eq!(weight(82.54), "82.5");
        assert_eq!(weight(0.0), "0");
        assert_eq!(title_case("barbell bench press"), "Barbell Bench Press");
        assert_eq!(title_case("push-up"), "Push-Up");
        assert_eq!(title_case(""), "");
    }

    #[test]
    fn numbers_and_times() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(10000), "10,000");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(time_12h(840), "2:00 PM");
        assert_eq!(time_12h(0), "12:00 AM");
        assert_eq!(time_12h(12 * 60), "12:00 PM");
        assert_eq!(time_24h(390), "06:30");
        assert_eq!(parse_hm("21:30"), Some(1290));
        assert_eq!(parse_hm("All day"), None);
    }
}
