use crate::{steam, store::{dir, Game}};
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::{fs, io::Read, path::Path};

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

fn fetch(url: &str, name: &str) -> Option<Vec<u8>> {
    let path = dir().join("art").join(name);
    if let Ok(b) = fs::read(&path) {
        return Some(b);
    }
    if !url.starts_with("https://") {
        return None;
    }
    let mut b = Vec::new();
    ureq::get(url)
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .ok()?
        .into_reader()
        .take(15_000_000)
        .read_to_end(&mut b)
        .ok()?;
    let _ = fs::write(path, &b);
    Some(b)
}

fn pixels(img: image::DynamicImage) -> Pixels {
    let rgba = img.to_rgba8();
    Pixels::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height())
}

fn key(g: &Game, kind: &str) -> String {
    let safe: String = g.id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    format!("{}-{safe}-{kind}", g.source)
}

/// Steam's own artwork cache; newer games keep files in hashed subfolders.
fn cached(dir: &Path, name: &str, depth: u8) -> Option<Vec<u8>> {
    if let Ok(b) = fs::read(dir.join(name)) {
        return Some(b);
    }
    if depth == 0 {
        return None;
    }
    fs::read_dir(dir).ok()?.flatten().find_map(|e| cached(&e.path(), name, depth - 1))
}

fn local(g: &Game, name: &str) -> Option<Vec<u8>> {
    if g.source != "Steam" {
        return None;
    }
    steam::roots().iter().find_map(|r| {
        let lib = r.join("appcache/librarycache");
        cached(&lib.join(&g.id), name, 2).or_else(|| fs::read(lib.join(format!("{}_{name}", g.id))).ok())
    })
}

/// Asks Steam's store for the real artwork address (no key needed).
fn store_asset(g: &Game, kind: &str) -> Option<Vec<u8>> {
    let id: u64 = (g.source == "Steam").then(|| g.id.parse().ok()).flatten()?;
    let input = serde_json::json!({"ids": [{"appid": id}],
        "context": {"language": "english", "country_code": "US"},
        "data_request": {"include_assets": true}});
    let v: serde_json::Value = ureq::get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/")
        .query("input_json", &input.to_string())
        .timeout(std::time::Duration::from_secs(15))
        .call().ok()?.into_json().ok()?;
    let a = &v["response"]["store_items"][0]["assets"];
    let file = a[kind].as_str().or_else(|| a["header"].as_str())?;
    let path = a["asset_url_format"].as_str()?.replace("${FILENAME}", file);
    fetch(&format!("https://shared.steamstatic.com/store_item_assets/{path}"), &key(g, kind))
}

fn art(g: &Game, url: &str, file: &str, kind: &str) -> Option<Vec<u8>> {
    local(g, file)
        .or_else(|| fetch(url, &key(g, kind)))
        .or_else(|| store_asset(g, kind))
        .or_else(|| local(g, "header.jpg"))
}

pub fn cover(g: &Game) -> Option<Pixels> {
    let b = art(g, &g.cover, "library_600x900.jpg", "library_capsule")?;
    Some(pixels(image::load_from_memory(&b).ok()?.thumbnail(400, 600)))
}

/// Hero art, shrunk and blurred here so the UI never blurs in real time.
pub fn wallpaper(g: &Game, blur: f32) -> Option<Pixels> {
    let b = art(g, &g.hero, "library_hero.jpg", "library_hero")?;
    let img = image::load_from_memory(&b).ok()?.thumbnail(1280, 1280);
    Some(pixels(if blur > 0.0 { img.blur(blur) } else { img }))
}
