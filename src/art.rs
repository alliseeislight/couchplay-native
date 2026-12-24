use image::imageops::FilterType;
use crate::{local, profile, steam, store::{dir, Game}};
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
    format!("{}-{safe}-{kind}-v2", g.source)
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
    let file = a[kind].as_str()?;
    let path = a["asset_url_format"].as_str()?.replace("${FILENAME}", file);
    fetch(&format!("https://shared.steamstatic.com/store_item_assets/{path}"), &key(g, kind))
}

/// Best quality first: your own Steam grid art, then 2x art, then standard.
fn art(g: &Game, hero: bool) -> Option<Vec<u8>> {
    let custom: &[&str] = if hero { &["_hero.png", "_hero.jpg"] } else { &["p.png", "p.jpg"] };
    let own = local::steam_users().iter().find_map(|d| {
        custom.iter().find_map(|end| fs::read(d.join("grid").join(format!("{}{end}", g.id))).ok())
    });
    if own.is_some() {
        return own;
    }
    let found;
    let g = match g.source.as_str() {
        "Steam" => g,
        "itch.io" => return fetch(&g.cover, &key(g, "cover")),
        _ => {
            found = steam::game(&profile::find_app(&g.title)?, &g.title, true);
            &found
        }
    };
    let (file, big, url) = if hero {
        ("library_hero.jpg", "library_hero_2x", g.hero.clone())
    } else {
        ("library_600x900.jpg", "library_capsule_2x", g.cover.clone())
    };
    let url_2x = url.replace(".jpg", "_2x.jpg");
    fetch(&url_2x, &key(g, big))
        .or_else(|| store_asset(g, big))
        .or_else(|| local(g, file))
        .or_else(|| fetch(&url, &key(g, file.trim_end_matches(".jpg"))))
        .or_else(|| store_asset(g, big.trim_end_matches("_2x")))
        .or_else(|| local(g, "header.jpg"))
        .or_else(|| store_asset(g, "header"))
}

/// Lanczos keeps edges clean when shrinking; never enlarge here.
fn fit(img: image::DynamicImage, w: u32, h: u32) -> image::DynamicImage {
    if img.width() <= w && img.height() <= h {
        img
    } else {
        img.resize(w, h, FilterType::Lanczos3)
    }
}

pub fn cover(g: &Game, square: bool, width: u32) -> Option<Pixels> {
    let img = image::load_from_memory(&art(g, false)?).ok()?;
    // Crop first, then size to the pixels the card really covers on screen.
    let side = img.width().min(img.height());
    let img = if square {
        img.crop_imm((img.width() - side) / 2, (img.height() - side) / 2, side, side)
    } else {
        img
    };
    Some(pixels(fit(img, width, width * 3 / 2)))
}

/// The game's transparent title logo, if Steam has one.
pub fn logo(g: &Game) -> Option<Pixels> {
    let id = if g.source == "Steam" { g.id.clone() } else { profile::find_app(&g.title)? };
    let found = steam::game(&id, &g.title, true);
    let url = found.hero.replace("library_hero.jpg", "logo.png");
    let b = local(&found, "logo.png").or_else(|| fetch(&url, &key(&found, "logo")))?;
    Some(pixels(fit(image::load_from_memory(&b).ok()?, 960, 480)))
}

pub fn wallpaper(g: &Game, blur: f32) -> Option<Pixels> {
    let img = image::load_from_memory(&art(g, true)?).ok()?;
    let img = fit(img, 3840, 2160);
    Some(pixels(if blur > 0.0 { fit(img, 1600, 1600).blur(blur) } else { img }))
}
