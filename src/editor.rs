//! Cover editor: search SteamGridDB by name, pick any artwork, crop it to a square.
use crate::{art, store::{self, Game}, ui::{App, Tile}};
use image::{DynamicImage, ImageFormat};
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc, thread};

#[derive(Default)]
struct Editor {
    game: Option<Game>,
    ids: Vec<u64>,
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
        return app.set_ed_status("Add your SteamGridDB key under Game accounts. You can still crop your poster.".into());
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
                (_, true) => "No games found. Try a shorter name.",
                _ => "Choose the right game.",
            }.into());
            let names: Vec<SharedString> = found.iter().map(|f| f.1.as_str().into()).collect();
            ED.with_borrow_mut(|e| e.ids = found.iter().map(|f| f.0).collect());
            app.set_results(ModelRc::from(Rc::new(VecModel::from(names))));
        });
    });
}

/// Step 2: every cover for the chosen game, square ones first.
fn show_art(app: &App, id: u64) {
    let turn = next_turn();
    ED.with_borrow_mut(|e| e.picked = Some(id));
    let which = app.get_ed_tab();
    let kind = ["grids", "heroes", "grids", "logos"][which.clamp(0, 3) as usize];
    app.set_editor(2);
    app.set_ed_cursor(0);
    app.set_thumbs(ModelRc::default());
    app.set_ed_status("Loading artwork…".into());
    let weak = app.as_weak();
    thread::spawn(move || {
        let reply = art::api(&format!("{kind}/game/{id}?types=static"));
        let mut list: Vec<(bool, String, String, String)> = reply
            .as_ref()
            .and_then(|v| v["data"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let (w, h) = (a["width"].as_u64()?, a["height"].as_u64()?);
                let thumb = a["thumb"].as_str()?.to_string();
                Some((w == h, format!("{w}×{h}"), thumb, a["url"].as_str()?.to_string()))
            })
            .collect();
        if which == 2 {
            list.retain(|a| a.1.split_once('×').is_some_and(|(w, h)| w.parse::<u32>().unwrap_or(0) < h.parse().unwrap_or(0)));
        }
        list.sort_by_key(|a| which == 0 && !a.0);
        list.truncate(18);
        let labels: Vec<(String, String)> = list.iter().map(|a| (a.1.clone(), a.2.clone())).collect();
        let _ = weak.upgrade_in_event_loop(move |app| {
            if !current(turn) {
                return;
            }
            app.set_ed_status(if list.is_empty() { "No artwork here. Go back or crop your poster." }
                else { "Pick an image." }.into());
            ED.with_borrow_mut(|e| e.urls = list.iter().map(|a| a.3.clone()).collect());
            let tiles: Vec<Tile> = list.iter()
                .map(|a| Tile { title: a.1.as_str().into(), ..Default::default() })
                .collect();
            app.set_thumbs(ModelRc::from(Rc::new(VecModel::from(tiles))));
        });
        for (i, (label, url)) in labels.into_iter().enumerate() {
            let Some(img) = art::fetch(&url, &format!("thumb-{id}-{which}-{i}"))
                .and_then(|b| image::load_from_memory(&b).ok()) else { continue };
            let small = img.thumbnail(360, 360);
            let _ = weak.upgrade_in_event_loop(move |app| {
                if current(turn) {
                    let tile = Tile { title: label.into(), cover: picture(&small), has_cover: true };
                    app.get_thumbs().set_row_data(i, tile);
                }
            });
        }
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
