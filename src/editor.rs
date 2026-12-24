//! Cover editor: search SteamGridDB by name, pick any artwork, crop it to a square.
use crate::{art, store::{self, Game}, ui::{App, Tile}};
use image::{DynamicImage, ImageFormat};
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc, thread};

#[derive(Default)]
struct Editor {
    game: Option<Game>,
    ids: Vec<u64>,
    names: Vec<String>,
    picked: Option<u64>,
    urls: Vec<String>,
    source: Option<DynamicImage>,
    /// Bumped on every new request so late replies are ignored.
    turn: u64,
}

/// (saved file, crop width / height) for the Home card, Background, Poster and Logo tabs.
const TABS: [(&str, f32); 4] = [("chosen2", 1.0), ("chosen-bg", 16.0 / 9.0), ("chosen-poster", 2.0 / 3.0), ("chosen-logo", 0.0)];

fn tab(app: &App) -> (&'static str, f32) {
    TABS[app.get_ed_tab().clamp(0, 3) as usize]
}

thread_local! {
    static ED: RefCell<Editor> = RefCell::default();
}

fn picture(img: &DynamicImage) -> Image {
    let rgba = img.to_rgba8();
    Image::from_rgba8(art::Pixels::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height()))
}

fn next_turn() -> u64 {
    ED.with_borrow_mut(|e| {
        e.turn += 1;
        e.turn
    })
}

fn current(turn: u64) -> bool {
    ED.with_borrow(|e| e.turn == turn)
}

pub fn open(app: &App, game: Game, details: String) {
    app.set_ed_title(game.title.clone().into());
    app.set_ed_info(details.into());
    app.set_query(game.title.replace('_', " ").into());
    ED.with_borrow_mut(|e| {
        e.game = Some(game);
        e.picked = None;
    });
    app.set_ed_tab(0);
    search(app);
}

/// Step 1: games whose name matches the search box.
pub fn search(app: &App) {
    ED.with_borrow_mut(|e| e.picked = None);
    let turn = next_turn();
    let query = app.get_query().trim().to_string();
    app.set_editor(1);
    app.set_ed_cursor(0);
    app.set_results(ModelRc::default());
    if store::get("sgdb_key").is_none() {
        ED.with_borrow_mut(|e| (e.ids, e.names) = (vec![0], vec![query.clone()]));
        return show_art(app, 0);
    }
    app.set_ed_status("Searching…".into());
    let weak = app.as_weak();
    thread::spawn(move || {
        let reply = art::api(&format!("search/autocomplete/{}", crate::steam::encode(&query)));
        let found: Vec<(u64, String)> = reply
            .as_ref()
            .and_then(|v| v["data"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|g| Some((g["id"].as_u64()?, g["name"].as_str()?.to_string())))
            .take(8)
            .collect();
        let _ = weak.upgrade_in_event_loop(move |app| {
            if !current(turn) {
                return;
            }
            app.set_ed_status(match (&reply, found.is_empty()) {
                (None, _) => "Couldn't reach SteamGridDB. Check your key and connection.",
                (_, true) => "Not on SteamGridDB. Try a shorter name, or Steam images.",
                _ => "Choose the right game.",
            }.into());
            // ID 0 means: skip SteamGridDB and show Steam's images only.
            let mut ids: Vec<u64> = found.iter().map(|f| f.0).collect();
            let mut all: Vec<String> = found.iter().map(|f| f.1.clone()).collect();
            let mut names: Vec<SharedString> = all.iter().map(|n| n.as_str().into()).collect();
            ids.push(0);
            all.push(app.get_query().into());
            names.push("Steam images only".into());
            ED.with_borrow_mut(|e| (e.ids, e.names) = (ids, all));
            app.set_results(ModelRc::from(Rc::new(VecModel::from(names))));
        });
    });
}

/// (label, small preview address, full image address)
type Art = (String, String, String);

/// Everything usable for this tab: SteamGridDB first, then Steam's own images.
fn gather(game: &Game, id: u64, name: &str, which: i32) -> Vec<Art> {
    let kinds: &[&str] = match which {
        1 => &["heroes", "grids"],
        3 => &["logos"],
        _ => &["grids", "heroes"],
    };
    let appid = crate::profile::find_app(name)
        .or_else(|| (game.source == "Steam").then(|| game.id.clone()));
    let mut owners = Vec::new();
    if id > 0 {
        owners.push(format!("game/{id}"));
    }
    owners.extend(appid.as_ref().map(|a| format!("steam/{a}")));

    let mut out: Vec<Art> = Vec::new();
    for kind in kinds {
        for owner in &owners {
            for page in 0..2 {
                let reply = art::api(&format!("{kind}/{owner}?types=static&limit=50&page={page}"));
                let items = reply.as_ref().and_then(|v| v["data"].as_array()).cloned().unwrap_or_default();
                for a in &items {
                    let (Some(thumb), Some(url)) = (a["thumb"].as_str(), a["url"].as_str()) else { continue };
                    if !out.iter().any(|o| o.2 == url) {
                        out.push((format!("{}×{}", a["width"], a["height"]), thumb.into(), url.into()));
                    }
                }
                if items.len() < 50 {
                    break;
                }
            }
        }
    }
    out.truncate(70);

    let Some(appid) = appid else { return out };
    let cdn = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}");
    let files: &[&str] = if which == 3 {
        &["logo.png"]
    } else {
        &["library_600x900_2x.jpg", "library_hero.jpg", "capsule_616x353.jpg", "header.jpg"]
    };
    for file in files {
        out.push(("Steam".into(), format!("{cdn}/{file}"), format!("{cdn}/{file}")));
    }
    if which != 3 {
        let reply: Option<serde_json::Value> = ureq::get("https://store.steampowered.com/api/appdetails")
            .query("appids", &appid)
            .timeout(std::time::Duration::from_secs(15))
            .call().ok().and_then(|r| r.into_json().ok());
        let shots = reply.as_ref().and_then(|v| v[&appid]["data"]["screenshots"].as_array());
        for shot in shots.into_iter().flatten() {
            if let (Some(thumb), Some(url)) = (shot["path_thumbnail"].as_str(), shot["path_full"].as_str()) {
                out.push(("Screenshot".into(), thumb.into(), url.into()));
            }
        }
    }
    out
}

/// Step 2: show previews as they arrive, so no empty boxes appear.
fn show_art(app: &App, id: u64) {
    let turn = next_turn();
    let which = app.get_ed_tab();
    let found = ED.with_borrow_mut(|e| {
        e.picked = Some(id);
        e.urls.clear();
        let name = e.ids.iter().position(|i| *i == id).and_then(|i| e.names.get(i).cloned());
        e.game.clone().map(|g| (name.unwrap_or_else(|| g.title.clone()), g))
    });
    let Some((name, game)) = found else { return };
    app.set_editor(2);
    app.set_ed_cursor(0);
    app.set_thumbs(ModelRc::from(Rc::new(VecModel::<Tile>::default())));
    app.set_ed_status("Loading artwork…".into());
    let weak = app.as_weak();
    thread::spawn(move || {
        let list = gather(&game, id, &name, which);
        for batch in list.chunks(8) {
            let loaded: Vec<Option<DynamicImage>> = thread::scope(|scope| {
                let jobs: Vec<_> = batch.iter().map(|a| scope.spawn(move || {
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    std::hash::Hash::hash(&a.1, &mut h);
                    let bytes = art::fetch(&a.1, &format!("thumb-{:x}", std::hash::Hasher::finish(&h)))?;
                    image::load_from_memory(&bytes).ok().map(|i| i.thumbnail(360, 360))
                })).collect();
                jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
            });
            let ready: Vec<(Art, DynamicImage)> = batch.iter().cloned().zip(loaded)
                .filter_map(|(a, i)| Some((a, i?)))
                .collect();
            let _ = weak.upgrade_in_event_loop(move |app| {
                if !current(turn) {
                    return;
                }
                let model = app.get_thumbs();
                let Some(tiles) = model.as_any().downcast_ref::<VecModel<Tile>>() else { return };
                for (a, img) in ready {
                    ED.with_borrow_mut(|e| e.urls.push(a.2));
                    tiles.push(Tile { title: a.0.into(), cover: picture(&img), has_cover: true });
                }
            });
        }
        let _ = weak.upgrade_in_event_loop(move |app| {
            if current(turn) {
                let n = app.get_thumbs().row_count();
                app.set_ed_status(if n == 0 { "Nothing found. Go back and try another name.".into() }
                    else { format!("{n} images. Scroll and pick one.").into() });
            }
        });
    });
}

/// Step 3: load an image (online or your own poster) into the cropper.
fn load(app: &App, url: Option<String>) {
    let which = app.get_ed_tab();
    let Some(game) = ED.with_borrow(|e| e.game.clone()) else { return };
    let turn = next_turn();
    app.set_ed_status("Loading image…".into());
    let weak = app.as_weak();
    thread::spawn(move || {
        let bytes = match &url {
            Some(u) => art::fetch(u, &art::key(&game, "editing-tmp")),
            None => art::art(&game, which == 1),
        };
        // A temporary download must not be reused for the next pick.
        let _ = std::fs::remove_file(store::dir().join("art").join(art::key(&game, "editing-tmp")));
        let img = bytes.and_then(|b| image::load_from_memory(&b).ok());
        let _ = weak.upgrade_in_event_loop(move |app| {
            if !current(turn) {
                return;
            }
            let Some(img) = img else {
                return app.set_ed_status("Couldn't load that image.".into());
            };
            let aspect = tab(&app).1;
            // Logos keep their shape and transparency: no cropping.
            if aspect == 0.0 {
                ED.with_borrow_mut(|e| e.source = Some(img));
                app.set_editor(3);
                save(&app);
                return app.invoke_ed_saved();
            }
            app.set_crop_aspect(aspect);
            app.set_crop_image(picture(&img));
            app.set_crop_w(img.width() as f32);
            app.set_crop_h(img.height() as f32);
            app.set_crop_x(0.5);
            app.set_crop_y(0.5);
            app.set_zoom(1.0);
            let exact = (img.width() as f32 / img.height() as f32 - aspect).abs() < 0.02;
            ED.with_borrow_mut(|e| e.source = Some(img));
            app.set_editor(3);
            app.set_ed_status(if exact { "It already fits. Save it, or zoom in." }
                else { "Drag or use the arrows to frame it, then save." }.into());
        });
    });
}

pub fn own_poster(app: &App) {
    load(app, None);
}

pub fn choose(app: &App, i: usize) {
    match app.get_editor() {
        1 => {
            if let Some(id) = ED.with_borrow(|e| e.ids.get(i).copied()) {
                show_art(app, id);
            }
        }
        2 => {
            if let Some(url) = ED.with_borrow(|e| e.urls.get(i).cloned()) {
                load(app, Some(url));
            }
        }
        _ => {}
    }
}

/// Saves exactly what the crop frame shows. Returns true if the tile should reload.
pub fn save(app: &App) -> bool {
    let result = ED.with_borrow(|e| {
        let (img, game) = (e.source.as_ref()?, e.game.as_ref()?);
        let (file, aspect) = tab(app);
        let path = store::dir().join("art").join(art::key(game, file));
        if aspect == 0.0 {
            return img.save_with_format(path, ImageFormat::Png).ok();
        }
        let (w, h) = (img.width() as f32, img.height() as f32);
        let cw = w.min(h * aspect) / app.get_zoom();
        let ch = cw / aspect;
        let x = (w - cw) * app.get_crop_x();
        let y = (h - ch) * app.get_crop_y();
        img.crop_imm(x as u32, y as u32, cw as u32, ch as u32)
            .save_with_format(path, ImageFormat::Png)
            .ok()
    });
    if result.is_some() {
        app.set_editor(0);
    } else {
        app.set_ed_status("Couldn't save that image.".into());
    }
    result.is_some()
}

pub fn reset(app: &App) {
    ED.with_borrow(|e| {
        if let Some(g) = &e.game {
            let _ = std::fs::remove_file(store::dir().join("art").join(art::key(g, tab(app).0)));
        }
    });
    app.set_editor(0);
}

pub fn back(app: &App) {
    next_turn();
    let to = match app.get_editor() {
        3 if app.get_thumbs().row_count() > 0 => 2,
        3 | 2 => 1,
        _ => 0,
    };
    app.set_ed_cursor(0);
    app.set_editor(to);
}

/// Arrow keys and D-pad: move the highlight, or the crop frame.
pub fn step(app: &App, dx: i32, dy: i32) {
    if app.get_editor() == 3 {
        app.set_crop_x((app.get_crop_x() + dx as f32 * 0.04).clamp(0.0, 1.0));
        app.set_crop_y((app.get_crop_y() + dy as f32 * 0.04).clamp(0.0, 1.0));
        return;
    }
    let (count, cols) = if app.get_editor() == 1 {
        (app.get_results().row_count(), 1)
    } else {
        (app.get_thumbs().row_count(), app.get_columns())
    };
    let next = app.get_ed_cursor() + dx + dy * cols;
    app.set_ed_cursor(next.clamp(0, (count as i32 - 1).max(0)));
}

pub fn confirm(app: &App) -> bool {
    if app.get_editor() == 3 {
        return save(app);
    }
    choose(app, app.get_ed_cursor() as usize);
    false
}

pub fn zoom(app: &App, by: f32) {
    app.set_zoom((app.get_zoom() + by).clamp(1.0, 3.0));
}

/// Switching tabs keeps the game you already chose.
pub fn set_tab(app: &App, to: i32) {
    app.set_ed_tab(to.rem_euclid(4));
    match ED.with_borrow(|e| e.picked) {
        Some(id) => show_art(app, id),
        None => app.set_editor(1),
    }
}
