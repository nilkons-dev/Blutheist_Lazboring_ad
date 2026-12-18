//! Offline checks for the login form. Nothing here stores or sends what the user types.

fn email_ok(v: &str) -> bool {
    let v = v.trim();
    !v.contains(char::is_whitespace)
        && v.split_once('@').is_some_and(|(name, domain)| {
            !name.is_empty()
                && !domain.contains('@')
                && domain.rsplit_once('.').is_some_and(|(a, b)| !a.is_empty() && b.len() >= 2)
        })
}

/// Error text for one field (0 = email or username, 1 = username, 2 = email, 3 = password).
pub fn check(field: usize, v: &str, signup: bool) -> &'static str {
    let t = v.trim();
    match field {
        0 if t.is_empty() => "Enter your email or username.",
        0 if t.contains('@') && !email_ok(t) => "That email doesn’t look right.",
        1 if !((3..=18).contains(&t.len()) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')) => {
            "Use 3–18 letters, numbers, dots or underscores."
        }
        2 if t.is_empty() => "Enter your email.",
        2 if !email_ok(t) => "That email doesn’t look right.",
        3 if v.is_empty() => "Enter your password.",
        3 if signup && v.chars().count() < 8 => "Use at least 8 characters.",
        _ => "",
    }
}

/// Password meter, 0..=4.
pub fn strength(v: &str) -> i32 {
    if v.is_empty() {
        return 0;
    }
    let n = v.chars().count();
    let has = |f: fn(char) -> bool| v.chars().any(f);
    let s = (n >= 8) as i32
        + (n >= 12) as i32
        + (has(char::is_lowercase) && has(char::is_uppercase)) as i32
        + (has(|c| c.is_ascii_digit()) && has(|c| !c.is_alphanumeric())) as i32;
    s.max(1)
}

/// "Did you mean …" for common domain typos.
pub fn suggest(v: &str) -> Option<String> {
    let (name, domain) = v.trim().split_once('@')?;
    let fixed = match domain.to_ascii_lowercase().as_str() {
        "gmial.com" | "gmai.com" | "gamil.com" | "gnail.com" | "gmail.con" => "gmail.com",
        "hotmial.com" => "hotmail.com",
        "yaho.com" | "yahooo.com" => "yahoo.com",
        "outlok.com" => "outlook.com",
        _ => return None,
    };
    Some(format!("{name}@{fixed}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_rules() {
        assert_eq!(check(0, "ankan", false), "");
        assert_ne!(check(0, "a@b", false), "");
        assert_ne!(check(1, "ab", true), "");
        assert_eq!(check(2, "a@b.co", true), "");
        assert_ne!(check(3, "short", true), "");
        assert_eq!(check(3, "short", false), "");
        assert_eq!(strength("Abcdefgh1234!"), 4);
        assert_eq!(suggest("a@gmial.com").as_deref(), Some("a@gmail.com"));
    }
}
