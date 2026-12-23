//! Non-Steam games (Steam shortcuts and desktop entries) and offline playtime.
use crate::{steam, store::{home, Game}};
use std::{collections::HashMap, fs, path::PathBuf};

pub fn steam_users() -> Vec<PathBuf> {
    steam::roots()
        .iter()
        .flat_map(|r| fs::read_dir(r.join("userdata")).into_iter().flatten().flatten())
        .map(|e| e.path().join("config"))
        .collect()
}

fn cstr(b: &[u8], i: &mut usize) -> String {
    let start = (*i).min(b.len());
    let end = b[start..].iter().position(|&c| c == 0).map_or(b.len(), |p| start + p);
    *i = end + 1;
    String::from_utf8_lossy(&b[start..end]).into_owned()
}

/// Games added to Steam by hand live in the binary shortcuts.vdf.
fn shortcuts() -> Vec<Game> {
    let mut out = Vec::new();
    for dir in steam_users() {
        let Ok(b) = fs::read(dir.join("shortcuts.vdf")) else { continue };
        let (mut i, mut appid) = (0, None::<u32>);
        while i < b.len() {
            let kind = b[i];
            i += 1;
            if kind == 8 {
                continue;
            }
            let key = cstr(&b, &mut i).to_lowercase();
            match kind {
                1 => {
                    let value = cstr(&b, &mut i);
                    let value = value.strip_suffix(".exe").map(String::from).unwrap_or(value);
                    if key == "appname" {
                        if let Some(id) = appid.take() {
                            let run = (u64::from(id) << 32) | 0x0200_0000;
                            out.push(entry("Non-Steam", id.to_string(), value, format!("steam://rungameid/{run}")));
                        }
                    }
                }
                2 => {
                    if key == "appid" {
                        appid = b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
                    }
                    i += 4;
                }
                _ => {}
            }
        }
    }
    out
}

fn entry(source: &str, id: String, title: String, target: String) -> Game {
    Game { source: source.into(), id, title, cover: String::new(), hero: String::new(), target, installed: true }
}

/// Native, Lutris and Heroic games that have a menu entry in the Game category.
fn desktop() -> Vec<Game> {
    let dirs = [
        home().join(".local/share/applications"),
        PathBuf::from("/usr/share/applications"),
        home().join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    let mut out: Vec<Game> = Vec::new();
    for e in dirs.iter().flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten()) {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "desktop") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let main: Vec<&str> = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1)
            .take_while(|l| !l.starts_with('[')).collect();
        let get = |k: &str| main.iter().find_map(|l| l.strip_prefix(k)).unwrap_or("").to_string();
        let title = get("Name=");
        let exec = get("Exec=");
        let launcher = ["Steam", "Lutris", "Heroic", "RetroArch", "Bottles", "ProtonUp", "Prism"]
            .iter().any(|x| title.starts_with(x));
        if !get("Categories=").split(';').any(|c| c == "Game") || get("NoDisplay=") == "true"
            || exec.contains("steam://") || title == "CouchPlay" || launcher || title.is_empty()
            || out.iter().any(|g| g.title == title)
        {
            continue;
        }
        let id = e.file_name().to_string_lossy().into_owned();
        out.push(entry("Linux", id, title, format!("desktop:{}", path.display())));
    }
    out
}

pub fn games() -> Vec<Game> {
    let mut all = shortcuts();
    all.extend(desktop());
    all
}

/// Every `"key" "value"` pair of a text VDF file, with the names of its parent blocks.
pub fn pairs(text: &str, mut each: impl FnMut(&[String], &str, &str)) {
    let (mut stack, mut pending) = (Vec::<String>::new(), String::new());
    for line in text.lines() {
        let p: Vec<&str> = line.split('"').collect();
        match line.trim() {
            "{" => stack.push(std::mem::take(&mut pending)),
            "}" => {
                stack.pop();
            }
            _ if p.len() == 3 => pending = p[1].to_string(),
            _ if p.len() >= 5 => each(&stack, p[1], p[3]),
            _ => {}
        }
    }
}

/// Minutes played, read from Steam's own files (no API key needed).
pub fn playtimes() -> HashMap<String, u64> {
    let mut out = HashMap::new();
    for dir in steam_users() {
        let Ok(text) = fs::read_to_string(dir.join("localconfig.vdf")) else { continue };
        pairs(&text, |stack, key, value| {
            if key == "Playtime" {
                if let (Some(id), Ok(m)) = (stack.last(), value.parse()) {
                    out.insert(id.clone(), m);
                }
            }
        });
    }
    out
}
