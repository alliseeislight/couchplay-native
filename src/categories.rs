//! Categories from Steam store metadata and the user's own Steam collections.
use crate::{local, profile, store::{self, Game}};
use serde_json::Value;
use std::{collections::HashMap, fs, thread, time::Duration};

/// App id to collection names, from Steam's local cloud storage file.
pub fn collections() -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for dir in local::steam_users() {
        let Ok(text) = fs::read_to_string(dir.join("cloudstorage/cloud-storage-namespace-1.json")) else { continue };
        let Ok(Value::Array(entries)) = serde_json::from_str(&text) else { continue };
        for e in entries {
            if !e[0].as_str().is_some_and(|k| k.starts_with("user-collections.")) {
                continue;
            }
            let Some(c) = e[1]["value"].as_str().and_then(|v| serde_json::from_str::<Value>(v).ok()) else { continue };
            let Some(name) = c["name"].as_str() else { continue };
            for id in c["added"].as_array().into_iter().flatten().filter_map(Value::as_u64) {
                out.entry(id.to_string()).or_default().push(name.to_string());
            }
        }
    }
    out
}

fn key(g: &Game) -> String {
    format!("tags-{}-{}", g.source, g.id)
}

pub fn of(g: &Game, collections: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut all: Vec<String> = store::get(&key(g)).unwrap_or_default()
        .split('|').filter(|t| !t.is_empty()).map(String::from).collect();
    all.extend(collections.get(&g.id).into_iter().flatten().cloned());
    all
}

fn lookup(g: &Game) -> Option<String> {
    let id = if g.source == "Steam" { g.id.clone() } else { profile::find_app(&g.title)? };
    let v: Value = ureq::get("https://store.steampowered.com/api/appdetails")
        .query("appids", &id).query("l", "english")
        .timeout(Duration::from_secs(15))
        .call().ok()?.into_json().ok()?;
    let d = &v[&id]["data"];
    let names = |k: &str| d[k].as_array().into_iter().flatten()
        .filter_map(|x| x["description"].as_str()).collect::<Vec<_>>();
    let mut tags: Vec<&str> = names("genres");
    if names("categories").iter().any(|c| ["Multi-player", "Co-op", "PvP"].contains(c)) {
        tags.push("Multiplayer");
    }
    if d["short_description"].as_str().is_some_and(|s| s.to_lowercase().contains("platformer")) {
        tags.push("Platformer");
    }
    Some(tags.join("|"))
}

/// Fetches tags for games that have none yet. Returns true if anything changed.
pub fn refresh() -> bool {
    let mut changed = false;
    for g in store::load() {
        if store::get(&key(&g)).is_some() {
            continue;
        }
        if let Some(tags) = lookup(&g) {
            changed |= store::set(&key(&g), &tags).is_ok();
        }
        // The store rate-limits quick requests.
        thread::sleep(Duration::from_millis(1500));
    }
    changed
}
