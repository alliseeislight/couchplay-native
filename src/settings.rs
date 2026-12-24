use crate::store;

pub const TABS: [&str; 6] = ["Appearance", "Home screen", "Sound", "Screen and time", "Controller", "System"];

pub enum Kind {
    /// The first choice is the default.
    Choice(&'static [&'static str]),
    /// min, max, step, default, unit
    Slider(f32, f32, f32, f32, &'static str),
    Action,
}
use Kind::*;

const SHOW: Kind = Choice(&["On", "Off"]);

pub const ALL: &[(usize, &str, &str, Kind)] = &[
    (0, "layout", "Home layout", Choice(&["Classic", "PS5"])),
    (0, "drift", "Moving background", SHOW),
    (0, "accent", "Accent colour", Choice(&["White", "Blue", "Red", "Green", "Purple", "Pink", "Orange", "Yellow", "Cyan"])),
    (0, "shape", "Game card shape", Choice(&["Square", "Tall"])),
    (0, "card_size", "Game card size", Slider(60.0, 160.0, 10.0, 100.0, "%")),
    (0, "gap", "Card spacing", Slider(4.0, 40.0, 4.0, 12.0, " px")),
    (0, "radius", "Corner roundness", Slider(0.0, 30.0, 2.0, 10.0, " px")),
    (0, "dim_pct", "Background dimming", Slider(0.0, 100.0, 10.0, 80.0, "%")),
    (0, "blur_px", "Background blur", Slider(0.0, 10.0, 1.0, 0.0, "")),
    (0, "anim_ms", "Animation time", Slider(0.0, 600.0, 50.0, 250.0, " ms")),
    (1, "row_pct", "Game row height", Slider(10.0, 68.0, 2.0, 54.0, "%")),
    (1, "title_px", "Game title size", Slider(14.0, 40.0, 1.0, 21.0, " px")),
    (1, "sort", "Sort library by", Choice(&["Name", "Most played", "Source"])),
    (1, "title", "Game title", SHOW),
    (1, "info", "Playtime and achievements", SHOW),
    (1, "hints", "Button hints", SHOW),
    (2, "volume", "Interface volume", Slider(0.0, 100.0, 10.0, 60.0, "%")),
    (3, "start_full", "Full screen", Choice(&["On", "Off"])),
    (3, "clock", "Clock", SHOW),
    (3, "hours", "Time format", Choice(&["24-hour", "12-hour"])),
    (3, "date", "Date", SHOW),
    (4, "swap", "Use Circle to confirm", Choice(&["Off", "On"])),
    (5, "accounts", "Game accounts", Action),
    (5, "rescan", "Rescan for games", Action),
    (5, "rest", "Enter rest mode", Action),
    (5, "quit", "Close CouchPlay", Action),
];

fn find(key: &str) -> Option<&'static Kind> {
    ALL.iter().find(|s| s.1 == key).map(|s| &s.3)
}

pub fn value(key: &str) -> String {
    let saved = store::get(key);
    match find(key) {
        Some(Choice(c)) => saved.filter(|v| c.contains(&v.as_str())).unwrap_or_else(|| c[0].into()),
        Some(Slider(min, max, _, default, _)) => {
            saved.and_then(|v| v.parse::<f32>().ok()).unwrap_or(*default).clamp(*min, *max).to_string()
        }
        _ => String::new(),
    }
}

pub fn num(key: &str) -> f32 {
    value(key).parse().unwrap_or(0.0)
}

pub fn cycle(key: &str, by: i32) {
    match find(key) {
        Some(Choice(c)) => {
            let now = c.iter().position(|x| *x == value(key)).unwrap_or(0) as i32;
            let _ = store::set(key, c[(now + by).rem_euclid(c.len() as i32) as usize]);
        }
        Some(Slider(min, max, step, ..)) => {
            let _ = store::set(key, &(num(key) + step * by as f32).clamp(*min, *max).to_string());
        }
        _ => {}
    }
}

pub fn slide(key: &str, fraction: f32) {
    if let Some(Slider(min, max, step, ..)) = find(key) {
        let v = min + ((max - min) * fraction / step).round() * step;
        let _ = store::set(key, &v.clamp(*min, *max).to_string());
    }
}
