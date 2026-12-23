use crate::store;

pub const TABS: [&str; 4] = ["Appearance", "Screen", "Clock", "Accounts"];

/// (tab, key, label, choices). The first choice is the default.
pub const ALL: &[(usize, &str, &str, &[&str])] = &[
    (0, "accent", "Accent colour", &["White", "Blue", "Red", "Green", "Purple", "Pink", "Orange", "Yellow", "Cyan"]),
    (0, "cards", "Game card position", &["Middle", "Top", "Bottom"]),
    (0, "shape", "Game card shape", &["Square", "Tall"]),
    (0, "size", "Game card size", &["Medium", "Large", "Extra large", "Small"]),
    (0, "corners", "Card corners", &["Rounded", "Square", "Soft"]),
    (0, "speed", "Animation speed", &["Normal", "Fast", "Slow", "Off"]),
    (0, "dim", "Background dimming", &["Medium", "Light", "Dark"]),
    (0, "blur", "Background blur", &["Off", "Soft", "Strong"]),
    (0, "title", "Large game title", &["Show", "Hide"]),
    (0, "hints", "Button hints", &["Show", "Hide"]),
    (1, "fullscreen", "Full screen", &["Off", "On"]),
    (2, "clock", "Clock", &["Show", "Hide"]),
    (2, "hours", "Time format", &["24-hour", "12-hour"]),
    (2, "date", "Date", &["Show", "Hide"]),
    (3, "accounts", "Game accounts", &["Open"]),
];

pub fn value(key: &str) -> String {
    let choices = ALL.iter().find(|s| s.1 == key).map(|s| s.3).unwrap_or(&[""]);
    store::get(key)
        .filter(|v| choices.contains(&v.as_str()))
        .unwrap_or_else(|| choices[0].into())
}

pub fn cycle(key: &str, by: i32) {
    let Some(s) = ALL.iter().find(|s| s.1 == key) else { return };
    let now = s.3.iter().position(|c| *c == value(key)).unwrap_or(0) as i32;
    let next = (now + by).rem_euclid(s.3.len() as i32) as usize;
    let _ = store::set(key, s.3[next]);
}
