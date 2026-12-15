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

/// Minutes since midnight -> "06:30 AM".
pub fn time_12h(minutes: u32) -> String {
    let h = (minutes / 60) % 24;
    let h12 = (h + 11) % 12 + 1;
    format!("{:02}:{:02} {}", h12, minutes % 60, if h < 12 { "AM" } else { "PM" })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_times() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(10000), "10,000");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(time_12h(840), "02:00 PM");
        assert_eq!(time_12h(0), "12:00 AM");
        assert_eq!(time_12h(12 * 60), "12:00 PM");
        assert_eq!(time_24h(390), "06:30");
        assert_eq!(parse_hm("21:30"), Some(1290));
        assert_eq!(parse_hm("All day"), None);
    }
}
