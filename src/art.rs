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
    if square {
        return square_tile(g, width).map(pixels);
    }
    let img = image::load_from_memory(&art(g, false)?).ok()?;
    Some(pixels(fit(img, width, width * 3 / 2)))
}

/// Never cuts a poster: your own square art, else wide art plus title logo,
/// else the whole poster over a blurred copy of itself.
fn api(path: &str) -> Option<serde_json::Value> {
    let token = format!("Bearer {}", crate::store::get("sgdb_key")?);
    ureq::get(&format!("https://www.steamgriddb.com/api/v2/{path}"))
        .set("Authorization", &token)
        .timeout(std::time::Duration::from_secs(15))
        .call().ok()?.into_json().ok()
}

/// SteamGridDB entries that could be this game. Strict mode rejects weak name matches.
fn owners(g: &Game) -> Vec<String> {
    if g.source == "Steam" {
        return vec![format!("steam/{}", g.id)];
    }
    let mut name = g.title.replace('_', " ").replace("NFS", "Need for Speed");
    if let Some((head, last)) = name.rsplit_once(' ') {
        if last.len() == 4 && last.parse::<u16>().is_ok() {
            name = head.to_string();
        }
    }
    let mut queries = vec![name.clone()];
    if let Some((head, _)) = name.split_once(" - ") {
        queries.push(head.to_string());
    }
    let mut out = Vec::new();
    for q in queries {
        let Some(found) = api(&format!("search/autocomplete/{}", steam::encode(&q))) else { continue };
        let words: Vec<String> = q.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !["", "and", "the", "of", "a"].contains(w))
            .map(String::from)
            .collect();
        for item in found["data"].as_array().into_iter().flatten().take(5) {
            let other = item["name"].as_str().unwrap_or("").to_lowercase();
            let theirs: Vec<&str> = other.split(|c: char| !c.is_alphanumeric()).collect();
            let hits = words.iter()
                .filter(|w| theirs.iter().any(|t| t == w || t.strip_suffix('s') == Some(w.as_str())))
                .count();
            if let Some(id) = item["id"].as_u64() {
                let owner = format!("game/{id}");
                if hits * 3 >= words.len() * 2 && !out.contains(&owner) {
                    out.push(owner);
                }
            }
        }
    }
    out
}

fn urls(owner: &str, kind: &str, query: &str) -> Vec<String> {
    api(&format!("{kind}/{owner}?types=static{query}"))
        .and_then(|v| v["data"].as_array().map(|a| {
            a.iter().filter_map(|x| x["url"].as_str().map(String::from)).collect()
        }))
        .unwrap_or_default()
}

fn sgdb(g: &Game, kind: &str, query: &str, slot: &str) -> Option<Vec<u8>> {
    let name = key(g, slot);
    if let Some(saved) = fetch("", &name) {
        return Some(saved);
    }
    let url = owners(g).iter().find_map(|o| urls(o, kind, query).into_iter().next())?;
    fetch(&url, &name)
}

const SQUARE: &str = "&dimensions=1024x1024,512x512";

/// Steps through covers: SteamGridDB matches, crops of your own poster, then automatic.
pub fn next_cover(g: &Game) -> Result<String, String> {
    let online: Vec<String> = owners(g).iter().flat_map(|o| urls(o, "grids", SQUARE)).collect();
    let poster = art(g, false).and_then(|b| image::load_from_memory(&b).ok()).filter(|p| p.height() > p.width());
    let crops = if poster.is_some() { 5 } else { 0 };
    let total = online.len() + crops + 1;
    let slot = format!("pick2_{}_{}", g.source, g.id);
    let n = crate::store::get(&slot).and_then(|v| v.parse::<usize>().ok()).map_or(0, |n| n + 1) % total;
    let chosen = dir().join("art").join(key(g, "chosen2"));
    let label = if n < online.len() {
        let bytes = fetch(&online[n], &key(g, &format!("choice2-{n}"))).ok_or("Download failed.")?;
        fs::write(&chosen, bytes).map_err(|e| e.to_string())?;
        format!("SteamGridDB cover {} of {}", n + 1, online.len())
    } else if let Some(p) = poster.filter(|_| n < online.len() + crops) {
        // Slide a square window down the poster: top, upper, middle, lower, bottom.
        let step = (n - online.len()) as u32;
        let y = (p.height() - p.width()) * step / 4;
        p.crop_imm(0, y, p.width(), p.width())
            .save_with_format(&chosen, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        format!("Your poster, crop {} of 5", step + 1)
    } else {
        let _ = fs::remove_file(&chosen);
        "Automatic cover".into()
    };
    crate::store::set(&slot, &n.to_string())?;
    Ok(label)
}

fn square_tile(g: &Game, size: u32) -> Option<image::DynamicImage> {
    use image::imageops::overlay;
    let size = size.min(1024);
    let own = local::steam_users().iter().find_map(|d| {
        ["_square.png", "_square.jpg"].iter()
            .find_map(|end| fs::read(d.join("grid").join(format!("{}{end}", g.id))).ok())
    });
    let own = fetch("", &key(g, "chosen2"))
        .or(own)
        .or_else(|| sgdb(g, "grids", SQUARE, "square3"));
    if let Some(img) = own.and_then(|b| image::load_from_memory(&b).ok()) {
        return Some(img.resize_to_fill(size, size, FilterType::Lanczos3));
    }
    let load = |b: Option<Vec<u8>>| b.and_then(|b| image::load_from_memory(&b).ok());
    if let (Some(hero), Some(logo)) = (
        load(art(g, true).or_else(|| sgdb(g, "heroes", "", "sgdb-hero3"))),
        load(logo_bytes(g).or_else(|| sgdb(g, "logos", "", "sgdb-logo2"))),
    ) {
        let mut tile = hero.resize_to_fill(size, size, FilterType::Lanczos3).to_rgba8();
        // Darken the lower part so the logo stays readable.
        for (_, y, p) in tile.enumerate_pixels_mut() {
            let shade = 1.0 - 0.7 * ((y as f32 / size as f32 - 0.4) / 0.6).max(0.0);
            for c in 0..3 {
                p[c] = (p[c] as f32 * shade) as u8;
            }
        }
        let logo = logo.resize(size * 86 / 100, size * 38 / 100, FilterType::Lanczos3).to_rgba8();
        let x = (size - logo.width()) / 2;
        let y = size - logo.height() - size * 7 / 100;
        overlay(&mut tile, &logo, x.into(), y.into());
        return Some(tile.into());
    }
    let poster = load(art(g, false))?;
    let back = poster.resize_to_fill(96, 96, FilterType::Triangle).blur(5.0).brighten(-40);
    let mut tile = back.resize_exact(size, size, FilterType::Triangle).to_rgba8();
    let front = poster.resize(size, size, FilterType::Lanczos3).to_rgba8();
    let x = (size - front.width()) / 2;
    let y = (size - front.height()) / 2;
    overlay(&mut tile, &front, x.into(), y.into());
    Some(tile.into())
}

fn logo_bytes(g: &Game) -> Option<Vec<u8>> {
    let id = if g.source == "Steam" { g.id.clone() } else { profile::find_app(&g.title)? };
    let found = steam::game(&id, &g.title, true);
    let url = found.hero.replace("library_hero.jpg", "logo.png");
    local(&found, "logo.png").or_else(|| fetch(&url, &key(&found, "logo")))
}

/// The game's transparent title logo, if Steam has one.
pub fn logo(g: &Game) -> Option<Pixels> {
    Some(pixels(fit(image::load_from_memory(&logo_bytes(g)?).ok()?, 960, 480)))
}

pub fn wallpaper(g: &Game, blur: f32) -> Option<Pixels> {
    let bytes = art(g, true).or_else(|| sgdb(g, "heroes", "", "sgdb-hero3"))?;
    let img = image::load_from_memory(&bytes).ok()?;
    let img = fit(img, 3840, 2160);
    Some(pixels(if blur > 0.0 { fit(img, 1600, 1600).blur(blur) } else { img }))
}
