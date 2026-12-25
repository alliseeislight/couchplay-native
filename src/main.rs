mod art;
mod editor;
mod categories;
mod media;
mod itch;
mod local;
mod profile;
mod settings;
mod sound;
mod steam;
mod store;
mod ui;

use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel, Weak};
use std::cell::RefCell;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::thread;
use std::time::Duration;
use store::Game;
use ui::{App, Row, Setting, Tile};
use std::collections::HashSet;

/// Covers are loaded for this many games either side of the selection.
const AROUND: usize = 20;

#[derive(Default)]
struct State {
    games: Vec<Game>,
    index: usize,
    generation: u64,
    show_a: bool,
    tab: usize,
    playtime: std::collections::HashMap<String, u64>,
    trophies: profile::Trophies,
    friends: Vec<String>,
    requested: HashSet<usize>,
    library: u64,
    row: usize,
    category: String,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

pub fn open(url: &str) -> Result<(), String> {
    let mut command = match url.strip_prefix("desktop:") {
        Some(path) => {
            let mut c = Command::new("gio");
            c.arg("launch").arg(path);
            c
        }
        None => {
            let mut c = Command::new("xdg-open");
            c.arg(url);
            c
        }
    };
    command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|mut c| {
            thread::spawn(move || c.wait());
        })
        .map_err(|e| format!("Could not open it: {e}"))
}

fn rows(tab: usize) -> Vec<&'static str> {
    settings::ALL.iter().filter(|s| s.0 == tab).map(|s| s.1).collect()
}

thread_local! {
    static PREVIEW: slint::Timer = slint::Timer::default();
}

fn tick_clock(app: &App) {
    let time = if settings::value("hours") == "24-hour" { "+%H:%M" } else { "+%-I:%M %p" };
    let read = |format: &str| {
        Command::new("date").arg(format).output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let show = |key: &str, format: &str| {
        SharedString::from(if settings::value(key) == "On" { read(format) } else { String::new() })
    };
    app.set_clock(show("clock", time));
    app.set_date(show("date", "+%a %-d %b"));
}

fn apply(app: &App) {
    let v = settings::value;
    let n = settings::num;
    let rgb = match v("accent").as_str() {
        "Blue" => 0x4c8dff, "Red" => 0xff4d5e, "Green" => 0x3ddc84, "Purple" => 0xa970ff,
        "Pink" => 0xff6fb5, "Orange" => 0xff9a3c, "Yellow" => 0xffd84d, "Cyan" => 0x3ee6e0,
        _ => 0xffffff,
    };
    app.set_accent(slint::Color::from_argb_encoded(0xff000000 | rgb));
    app.set_square(v("shape") == "Square");
    app.set_card(1.4 * n("card_size"));
    app.set_gap(n("gap"));
    app.set_corner(n("radius"));
    app.set_dim(n("dim_pct") / 100.0);
    app.set_speed(n("anim_ms") as i64);
    app.set_row_pos(n("row_pct") / 100.0);
    app.set_title_size(n("title_px"));
    app.set_show_title(v("title") == "On");
    app.set_show_info(v("info") == "On");
    app.set_show_hints(v("hints") == "On");
    app.set_ps5(v("layout") == "PS5");
    app.set_moving(v("drift") == "On");
    tick_clock(app);

    let tab = STATE.with_borrow(|s| {
        app.set_tab(s.tab as i32);
        app.set_cursor(s.row as i32);
        s.tab
    });
    let list: Vec<Setting> = settings::ALL.iter().filter(|x| x.0 == tab).map(|x| {
        let value = v(x.1);
        let (kind, text, frac) = match &x.3 {
            settings::Kind::Choice(c) if c.contains(&"On") => (1, value, 0.0),
            settings::Kind::Choice(_) => (0, value, 0.0),
            settings::Kind::Slider(min, max, _, _, unit) => (2, format!("{value}{unit}"), (n(x.1) - min) / (max - min)),
            settings::Kind::Action if x.1 == "wp_pick" => (0, media::current()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "Game art".into()), 0.0),
            settings::Kind::Action => (3, value, 0.0),
        };
        Setting { label: x.2.into(), value: text.into(), kind, frac }
    }).collect();
    // Update rows in place so a slider being dragged is not rebuilt.
    let model = app.get_rows();
    let same = model.row_count() == list.len()
        && list.iter().enumerate().all(|(i, r)| model.row_data(i).is_some_and(|m| m.label == r.label));
    if same {
        for (i, r) in list.into_iter().enumerate() {
            model.set_row_data(i, r);
        }
    } else {
        app.set_rows(ModelRc::from(Rc::new(VecModel::from(list))));
    }
}

fn pick_tab(app: &App, tab: i32) {
    STATE.with_borrow_mut(|s| {
        s.tab = tab.rem_euclid(settings::TABS.len() as i32) as usize;
        s.row = 0;
    });
    sound::tick();
    apply(app);
}

/// Hides the settings for a moment so a slider change can be seen.
fn show_preview(app: &App) {
    app.set_preview(true);
    let weak = app.as_weak();
    PREVIEW.with(|t| t.start(slint::TimerMode::SingleShot, Duration::from_millis(1300), move || {
        if let Some(app) = weak.upgrade() {
            app.set_preview(false);
        }
    }));
}

fn changed(app: &App, key: &str) {
    apply(app);
    match key {
        "shape" | "sort" => reload(app),
        "blur_px" => focus(app),
        "card_size" => {
            // Old pictures stay up until the sharper ones arrive.
            STATE.with_borrow_mut(|s| {
                s.requested.clear();
                s.library += 1;
            });
            load_covers(app);
        }
        _ => {}
    }
}

fn run_action(app: &App, key: &str) {
    match key {
        "edit_home" => {
            app.set_in_settings(false);
            app.set_editing_home(true);
        }
        "wp_add" => {
            let filter = ["png", "jpg", "jpeg", "webp", "gif", "mp4", "webm", "mkv", "mov"];
            if let Some(path) = pick_file(app, &filter) {
                match media::add(&path) {
                    Ok(saved) => select_wallpaper(app, &saved.to_string_lossy()),
                    Err(e) => app.set_status(e.into()),
                }
            }
        }
        "wp_pick" => cycle_wallpaper(app, 1),
        "wp_remove" => {
            if let Some(path) = media::current() {
                media::stop();
                let _ = std::fs::remove_file(path);
                select_wallpaper(app, "");
            }
        }
        "logo_reset" => {
            let _ = store::set("app_logo", "");
            app.set_logo(icon(include_str!("../assets/logo.svg")));
        }
        "app_logo" => {
            let full = app.window().is_fullscreen();
            app.window().set_fullscreen(false);
            let file = rfd::FileDialog::new().add_filter("Logo image", &["png", "jpg", "jpeg", "webp", "svg"]).pick_file();
            app.window().set_fullscreen(full);
            if let Some(path) = file {
                let loaded = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
                    std::fs::read(&path).ok().and_then(|b| Image::load_from_svg_data(&b).ok())
                } else {
                    std::fs::read(&path).ok().and_then(|b| image::load_from_memory(&b).ok()).map(|img| {
                        let rgba = img.to_rgba8();
                        let px = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
                        Image::from_rgba8(px)
                    })
                };
                if let Some(img) = loaded {
                    app.set_logo(img);
                    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                    let kept = store::dir().join(format!("logo.{ext}"));
                    let _ = std::fs::copy(&path, &kept);
                    let _ = store::set("app_logo", &kept.to_string_lossy());
                    app.set_status("App logo updated.".into());
                } else { app.set_status("Could not load that logo file.".into()); }
            }
        }
        "accounts" => {
            app.set_in_settings(false);
            app.set_signing_in(true);
        }
        "rescan" => {
            let mut found = steam::installed();
            found.extend(local::games());
            match store::save(&found) {
                Ok(()) => app.set_status("Library rescanned.".into()),
                Err(e) => app.set_status(e.into()),
            }
            reload(app);
            app.set_in_settings(false);
        }
        _ => {}
    }
}

/// x: -1/1 adjusts, 2 confirms. y moves the highlight.
fn nav(app: &App, x: i32, y: i32) {
    let (tab, row) = STATE.with_borrow_mut(|s| {
        let last = rows(s.tab).len() as i32 - 1;
        s.row = (s.row as i32 + y).clamp(0, last) as usize;
        (s.tab, s.row)
    });
    sound::tick();
    let key = rows(tab)[row];
    let kind = &settings::ALL.iter().find(|s| s.1 == key).unwrap().3;
    match kind {
        settings::Kind::Action if x == 2 => {
            run_action(app, key);
            return apply(app);
        }
        settings::Kind::Action if key == "wp_pick" && x != 0 => {
            cycle_wallpaper(app, x);
            show_preview(app);
            return apply(app);
        }
        settings::Kind::Slider(..) if x == -1 || x == 1 => {
            settings::cycle(key, x);
            show_preview(app);
        }
        settings::Kind::Choice(_) if x != 0 => settings::cycle(key, if x == 2 { 1 } else { x }),
        _ => return apply(app),
    }
    changed(app, key);
}

fn load_covers(app: &App) {
    let (wanted, library) = STATE.with_borrow_mut(|s| {
        let from = s.index.saturating_sub(AROUND);
        let to = (s.index + AROUND).min(s.games.len());
        let mut wanted: Vec<(usize, Game)> = (from..to)
            .filter(|i| s.requested.insert(*i))
            .map(|i| (i, s.games[i].clone()))
            .collect();
        wanted.sort_by_key(|w| w.0.abs_diff(s.index));
        (wanted, s.library)
    });
    if wanted.is_empty() {
        return;
    }
    let square = settings::value("shape") == "Square";
    // Physical width of the selected card, so scaled displays stay sharp.
    let screen = app.window().size().width.max(1920) as f32;
    let factor = if square { 0.87 } else { 0.8 };
    let width = (1.4 * settings::num("card_size") * screen / 1280.0 * factor * 1.28).ceil() as u32;
    let weak = app.as_weak();
    thread::spawn(move || {
        for (i, g) in wanted {
            let Some(px) = art::cover(&g, square, width) else { continue };
            let _ = weak.upgrade_in_event_loop(move |app| {
                if STATE.with_borrow(|s| s.library) != library {
                    return;
                }
                if let Some(mut tile) = app.get_tiles().row_data(i) {
                    tile.cover = Image::from_rgba8(px);
                    tile.has_cover = true;
                    app.get_tiles().set_row_data(i, tile);
                }
            });
        }
    });
}

/// Builds the card list once; moving afterwards only changes the selection.
fn reload(app: &App) {
    let sort = settings::value("sort");
    STATE.with_borrow_mut(|s| {
        let keep = s.games.get(s.index).map(|g| (g.source.clone(), g.id.clone()));
        s.games = store::load();
        let category = s.category.clone();
        let collections = categories::collections();
        let tagged: Vec<Vec<String>> = s.games.iter().map(|g| categories::of(g, &collections)).collect();
        let mut names: Vec<String> = tagged.iter().flatten().cloned().collect();
        names.sort();
        names.dedup();
        names.insert(0, "All games".into());
        app.set_cat_index(names.iter().position(|n| *n == category).unwrap_or(0) as i32);
        app.set_category(category.as_str().into());
        if names.contains(&category) && category != "All games" {
            let mut keep_it = tagged.iter().map(|t| t.contains(&category));
            s.games.retain(|_| keep_it.next().unwrap_or(false));
        }
        let names: Vec<SharedString> = names.iter().map(|n| n.as_str().into()).collect();
        app.set_categories(ModelRc::from(Rc::new(VecModel::from(names))));
        let times = &s.playtime;
        match sort.as_str() {
            "Most played" => s.games.sort_by_key(|g| std::cmp::Reverse(times.get(&g.id).copied().unwrap_or(0))),
            "Source" => s.games.sort_by(|a, b| a.source.cmp(&b.source)),
            _ => s.games.sort_by_key(|g| g.title.to_lowercase()),
        }
        s.index = keep.and_then(|k| s.games.iter().position(|g| g.source == k.0 && g.id == k.1)).unwrap_or(0);
        s.requested.clear();
        s.library += 1;
        let tiles: Vec<Tile> = s.games.iter()
            .map(|g| Tile { title: g.title.clone().into(), ..Default::default() })
            .collect();
        app.set_tiles(ModelRc::from(Rc::new(VecModel::from(tiles))));
    });
    focus(app);
}

/// Updates the title, wallpaper and stats for the selected game.
fn focus(app: &App) {
    load_covers(app);
    let blur = settings::num("blur_px");
    let (current, generation, time) = STATE.with_borrow_mut(|s| {
        s.generation += 1;
        s.trophies = Default::default();
        app.set_selected(s.index as i32);
        let current = s.games.get(s.index).cloned();
        app.set_heading(current.as_ref().map_or("No games found".into(), |g| g.title.clone().into()));
        let time = current.as_ref().and_then(|g| s.playtime.get(&g.id))
            .map_or("Not yet".to_string(), |m| format!("{}h {}m", m / 60, m % 60));
        (current, s.generation, time)
    });
    set_stats(app, vec![row("Time played", time.as_str())]);
    app.set_game_logo(Image::default());
    app.set_custom_logo(false);
    let Some(g) = current else { return };

    // Wait until scrolling pauses before fetching anything heavy.
    let weak = app.as_weak();
    slint::Timer::single_shot(Duration::from_millis(220), move || {
        if STATE.with_borrow(|s| s.generation) != generation {
            return;
        }
        if media::current().is_none() {
            let (art_game, art_weak) = (g.clone(), weak.clone());
            thread::spawn(move || {
                let px = art::wallpaper(&art_game, blur);
                let _ = art_weak.upgrade_in_event_loop(move |app| {
                    STATE.with_borrow_mut(|s| {
                        if s.generation != generation { return; }
                        s.show_a = !s.show_a;
                        let img = px.map(Image::from_rgba8).unwrap_or_default();
                        if s.show_a { app.set_wall_a(img); } else { app.set_wall_b(img); }
                        app.set_show_a(s.show_a);
                    })
                });
            });
        }
        let (logo_game, logo_weak) = (g.clone(), weak.clone());
        thread::spawn(move || {
            let Some(px) = art::logo(&logo_game) else { return };
            let _ = logo_weak.upgrade_in_event_loop(move |app| {
                if STATE.with_borrow(|s| s.generation) == generation {
                    app.set_game_logo(Image::from_rgba8(px));
                    let custom = STATE.with_borrow(|s| s.games.get(s.index).is_some_and(art::has_custom_logo));
                    app.set_custom_logo(custom);
                }
            });
        });
        thread::spawn(move || {
            let appid = if g.source == "Steam" { Some(g.id.clone()) } else { profile::find_app(&g.title) };
            let trophies = appid.as_deref().filter(|_| g.source == "Steam").and_then(profile::trophies);
            let info = if trophies.is_none() { appid.as_deref().and_then(profile::store_info) } else { None };
            let _ = weak.upgrade_in_event_loop(move |app| {
                STATE.with_borrow_mut(|s| {
                    if s.generation != generation {
                        return;
                    }
                    let mut stats = vec![row("Time played", time.as_str())];
                    if let Some(t) = trophies {
                        stats.push(row("Progress", t.progress.as_str()));
                        stats.push(row("Last achievement", t.latest.as_str()));
                        s.trophies = t;
                    } else if let Some((released, genre)) = info {
                        stats.push(row("Released", released));
                        stats.push(row("Genre", genre));
                    } else {
                        stats.push(row("Source", g.source.as_str()));
                    }
                    set_stats(&app, stats);
                })
            });
        });
    });
}

fn set_stats(app: &App, rows: Vec<Row>) {
    app.set_stats(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn icon(svg: &str) -> Image {
    Image::load_from_svg_data(svg.as_bytes()).unwrap_or_default()
}

fn set_entries(app: &App, panel: i32, rows: Vec<Row>) {
    app.set_entries(ModelRc::from(Rc::new(VecModel::from(rows))));
    app.set_entry(0);
    app.set_panel(panel);
}

fn row(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Row {
    Row { label: label.into(), value: value.into() }
}

/// 0 = my profile, 1 = friends, 2 = achievements.
fn open_panel(app: &App, which: i32) {
    if profile::steam_id().is_none() {
        app.set_signing_in(true);
        app.set_status("Sign in with Steam first.".into());
    } else if which == 0 {
        if let Err(e) = open("steam://url/SteamIDMyProfile") {
            app.set_status(e.into());
        }
    } else if which == 2 {
        let mut rows: Vec<Row> = STATE.with_borrow(|s| s.trophies.list.iter()
            .map(|(n, done)| row(n.as_str(), if *done { "Unlocked" } else { "Locked" }))
            .collect());
        if rows.is_empty() {
            rows.push(row("No achievements to show", ""));
        }
        set_entries(app, 2, rows);
    } else {
        STATE.with_borrow_mut(|s| s.friends.clear());
        set_entries(app, 1, vec![row("Loading…", "")]);
        let weak = app.as_weak();
        thread::spawn(move || {
            let result = profile::friends();
            let _ = weak.upgrade_in_event_loop(move |app| {
                if app.get_panel() != 1 {
                    return;
                }
                match result {
                    Ok(list) => {
                        STATE.with_borrow_mut(|s| s.friends = list.iter().map(|f| f.id.clone()).collect());
                        set_entries(&app, 1, list.iter().map(|f| row(f.name.as_str(), f.status.as_str())).collect());
                    }
                    Err(e) => set_entries(&app, 1, vec![row(e, "")]),
                }
            });
        });
    }
}

fn scroll(app: &App, by: i32) {
    let last = app.get_entries().row_count() as i32 - 1;
    app.set_entry((app.get_entry() + by).clamp(0, last.max(0)));
}

/// Choosing a friend opens a Steam chat with them.
fn pick(app: &App, i: i32) {
    app.set_entry(i);
    if app.get_panel() != 1 {
        return;
    }
    if let Some(id) = STATE.with_borrow(|s| s.friends.get(i as usize).cloned()) {
        if let Err(e) = open(&format!("steam://friends/message/{id}")) {
            app.set_status(e.into());
        }
    }
}

fn load_profile(app: &App) {
    let weak = app.as_weak();
    thread::spawn(move || {
        let me = profile::me();
        let times = profile::playtimes();
        let _ = weak.upgrade_in_event_loop(move |app| {
            if let Some((name, bytes)) = me {
                app.set_user(name.into());
                if let Ok(img) = image::load_from_memory(&bytes) {
                    let rgba = img.to_rgba8();
                    let px = art::Pixels::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
                    app.set_avatar(Image::from_rgba8(px));
                }
            }
            STATE.with_borrow_mut(|s| s.playtime.extend(times));
            if !app.get_signing_in() {
                reload(&app);
            }
        });
    });
}

fn edit_cover(app: &App) {
    let found = STATE.with_borrow(|s| {
        s.games.get(s.index).map(|g| {
            let played = s.playtime.get(&g.id)
                .map_or("not played yet".into(), |m| format!("{}h {}m played", m / 60, m % 60));
            (g.clone(), format!("{}  •  ID {}  •  {played}", g.source, g.id))
        })
    });
    let Some((game, details)) = found else { return };
    sound::confirm();
    editor::open(app, game, details);
}

fn pick_file(app: &App, types: &[&str]) -> Option<std::path::PathBuf> {
    let full = app.window().is_fullscreen();
    app.window().set_fullscreen(false);
    let file = rfd::FileDialog::new().add_filter("Files", types).pick_file();
    app.window().set_fullscreen(full);
    file
}

fn select_wallpaper(app: &App, path: &str) {
    let _ = store::set("custom_wallpaper", path);
    media::play(app.as_weak());
    if path.is_empty() {
        focus(app);
    }
}

fn cycle_wallpaper(app: &App, by: i32) {
    let mut all = vec![String::new()];
    all.extend(media::list().iter().map(|p| p.to_string_lossy().into_owned()));
    let now = media::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let at = all.iter().position(|p| *p == now).unwrap_or(0) as i32;
    select_wallpaper(app, &all[(at + by).rem_euclid(all.len() as i32) as usize]);
}

fn cycle_category(app: &App, by: i32) {
    let list = app.get_categories();
    let next = (app.get_cat_index() + by).rem_euclid(list.row_count().max(1) as i32);
    if let Some(name) = list.row_data(next as usize) {
        app.invoke_select_category(name);
    }
}

fn home_load(app: &App) {
    let get = |k: &str| store::get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(-1.0);
    app.set_clock_x(get("clock_x"));
    app.set_clock_y(get("clock_y"));
    app.set_date_x(get("date_x"));
    app.set_date_y(get("date_y"));
}

/// Moves the selected element by 1% of the screen per press.
fn home_nudge(app: &App, x: i32, y: i32) {
    let step = |v: f32, d: i32, start: f32| ((if v < 0.0 { start } else { v }) + d as f32 * 0.01).clamp(0.0, 1.0);
    if app.get_edit_target() == 0 {
        app.set_clock_x(step(app.get_clock_x(), x, 0.0));
        app.set_clock_y(step(app.get_clock_y(), y, 0.97));
    } else {
        app.set_date_x(step(app.get_date_x(), x, 0.0));
        app.set_date_y(step(app.get_date_y(), y, 1.0));
    }
}

fn step(app: &App, by: i32) {
    let moved = STATE.with_borrow_mut(|s| {
        let last = s.games.len().saturating_sub(1) as i32;
        let next = (s.index as i32 + by).clamp(0, last) as usize;
        let moved = next != s.index;
        s.index = next;
        moved
    });
    if moved {
        sound::tick();
        focus(app);
    }
}

fn show_library(app: &App) {
    app.set_signing_in(false);
    reload(app);
    load_profile(app);
}

fn job(weak: Weak<App>, work: impl FnOnce() -> Result<Vec<Game>, String> + Send + 'static) {
    if let Some(app) = weak.upgrade() {
        app.set_busy(true);
        app.set_status("Loading library…".into());
    }
    thread::spawn(move || {
        let result = work().and_then(|g| store::save(&g).map(|_| g.len()));
        let _ = weak.upgrade_in_event_loop(move |app| {
            app.set_busy(false);
            match result {
                Ok(n) => app.set_status(format!("Added {n} games.").into()),
                Err(e) => app.set_status(e.into()),
            }
        });
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut found = steam::installed();
    found.extend(local::games());
    store::save(&found)?;
    STATE.with_borrow_mut(|s| s.playtime = local::playtimes());
    let app = App::new()?;
    app.set_steam_key(store::get("steam_key").unwrap_or_default().into());
    app.set_sgdb_key(store::get("sgdb_key").unwrap_or_default().into());
    app.set_itch_key(store::get("itch_key").unwrap_or_default().into());
    if store::get("steam_id").is_some() {
        app.set_steam_state("Signed in".into());
    }

    let names: Vec<SharedString> = settings::TABS.iter().map(|t| (*t).into()).collect();
    app.set_tabs(ModelRc::from(Rc::new(VecModel::from(names))));
    apply(&app);
    app.set_logo(icon(include_str!("../assets/logo.svg")));
    if let Some(path) = store::get("app_logo") {
        let custom_logo = if path.to_ascii_lowercase().ends_with(".svg") {
            std::fs::read(&path).ok().and_then(|b| Image::load_from_svg_data(&b).ok())
        } else {
            std::fs::read(&path).ok().and_then(|b| image::load_from_memory(&b).ok()).map(|img| {
                let rgba = img.to_rgba8();
                let px = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
                Image::from_rgba8(px)
            })
        };
        if let Some(img) = custom_logo { app.set_logo(img); }
    }
    media::play(app.as_weak());
    home_load(&app);
    app.set_gear_icon(icon(include_str!("../assets/gear.svg")));
    app.set_chat_icon(icon(include_str!("../assets/chat.svg")));
    app.set_trophy_icon(icon(include_str!("../assets/trophy.svg")));
    app.set_cross_icon(icon(include_str!("../assets/cross.svg")));
    app.set_square_icon(icon(include_str!("../assets/square.svg")));
    app.set_triangle_icon(icon(include_str!("../assets/triangle.svg")));
    app.set_options_icon(icon(include_str!("../assets/options.svg")));
    let w = app.as_weak();
    app.on_cycle_category(move |by| { if let Some(a) = w.upgrade() { cycle_category(&a, by) } });
    let w = app.as_weak();
    app.on_home_nudge(move |x, y| { if let Some(a) = w.upgrade() { home_nudge(&a, x, y) } });
    let w = app.as_weak();
    app.on_home_cancel(move || { if let Some(a) = w.upgrade() { home_load(&a); a.set_editing_home(false); } });
    let w = app.as_weak();
    app.on_home_reset(move || {
        if let Some(a) = w.upgrade() {
            a.set_clock_x(-1.0);
            a.set_clock_y(-1.0);
            a.set_date_x(-1.0);
            a.set_date_y(-1.0);
        }
    });
    let w = app.as_weak();
    app.on_home_save(move || {
        if let Some(a) = w.upgrade() {
            for (k, v) in [("clock_x", a.get_clock_x()), ("clock_y", a.get_clock_y()),
                           ("date_x", a.get_date_x()), ("date_y", a.get_date_y())] {
                let _ = store::set(k, &v.to_string());
            }
            a.set_editing_home(false);
        }
    });
    // Look up genres in the background, then rebuild the category row.
    let w = app.as_weak();
    thread::spawn(move || {
        if categories::refresh() {
            let _ = w.upgrade_in_event_loop(|a| if !a.get_signing_in() { reload(&a) });
        }
    });

    let w = app.as_weak();
    app.on_select_category(move |category| {
        if let Some(app) = w.upgrade() {
            STATE.with_borrow_mut(|s| { s.category = category.to_string(); });
            app.set_category(category);
            reload(&app);
        }
    });

    let w = app.as_weak();
    app.on_open_panel(move |p| {
        if let Some(app) = w.upgrade() {
            open_panel(&app, p);
        }
    });
    let w = app.as_weak();
    app.on_close_panel(move || {
        if let Some(app) = w.upgrade() {
            app.set_panel(0);
        }
    });
    let w = app.as_weak();
    app.on_pick(move |i| {
        if let Some(app) = w.upgrade() {
            pick(&app, i);
        }
    });
    let w = app.as_weak();
    app.on_scroll(move |by| {
        if let Some(app) = w.upgrade() {
            scroll(&app, by);
        }
    });

    let w = app.as_weak();
    app.on_open_settings(move || {
        if let Some(app) = w.upgrade() {
            app.set_in_settings(true);
            app.set_preview(false);
            sound::confirm();
            pick_tab(&app, 0);
        }
    });
    let w = app.as_weak();
    app.on_pick_tab(move |t| {
        if let Some(app) = w.upgrade() {
            pick_tab(&app, t);
        }
    });
    let w = app.as_weak();
    app.on_slide(move |row, fraction| {
        if let Some(app) = w.upgrade() {
            let tab = STATE.with_borrow_mut(|s| {
                s.row = row as usize;
                s.tab
            });
            let key = rows(tab)[row as usize];
            let before = settings::value(key);
            settings::slide(key, fraction);
            show_preview(&app);
            if settings::value(key) != before {
                changed(&app, key);
            }
        }
    });
    let w = app.as_weak();
    app.on_change(move |row, by| {
        if let Some(app) = w.upgrade() {
            STATE.with_borrow_mut(|s| s.row = row as usize);
            nav(&app, by, 0);
        }
    });
    let w = app.as_weak();
    app.on_nav(move |x, y| {
        if let Some(app) = w.upgrade() {
            nav(&app, x, y);
        }
    });
    let w = app.as_weak();
    app.on_toggle_full(move || {
        if let Some(app) = w.upgrade() {
            let full = !app.window().is_fullscreen();
            app.window().set_fullscreen(full);
        }
    });

    let w = app.as_weak();
    app.on_steam_sign_in(move || {
        let Some(app) = w.upgrade() else { return };
        app.set_busy(true);
        app.set_status("Finish signing in with your browser.".into());
        let w = w.clone();
        thread::spawn(move || {
            let result = steam::sign_in().and_then(|id| store::set("steam_id", &id));
            let _ = w.upgrade_in_event_loop(move |app| {
                app.set_busy(false);
                match result {
                    Ok(()) => {
                        app.set_steam_state("Signed in".into());
                        app.set_status("Now paste your Web API key and load your library.".into());
                    }
                    Err(e) => app.set_status(e.into()),
                }
            });
        });
    });

    let w = app.as_weak();
    app.on_steam_sync(move || {
        let Some(app) = w.upgrade() else { return };
        let key = app.get_steam_key().trim().to_string();
        let Some(id) = store::get("steam_id") else {
            return app.set_status("Sign in with Steam first.".into());
        };
        if key.is_empty() {
            return app.set_status("Paste your Steam Web API key first.".into());
        }
        job(w.clone(), move || {
            let games = steam::owned(&key, &id)?;
            store::set("steam_key", &key)?;
            Ok(games)
        });
    });

    macro_rules! on {
        ($setter:ident, |$app:ident $(, $arg:ident)*| $body:expr) => {
            let w = app.as_weak();
            app.$setter(move |$($arg),*| {
                if let Some($app) = w.upgrade() {
                    $body;
                }
            });
        };
    }
    on!(on_edit_cover, |a| edit_cover(&a));
    on!(on_ed_upload, |a, logo| editor::upload(&a, logo));
    on!(on_ed_add_logo, |a| editor::add_logo(&a));
    on!(on_ed_pick_logo, |a, i| editor::pick_logo(&a, i as usize));
    on!(on_ed_remove_logo, |a| editor::remove_logo(&a));
    on!(on_ed_logo_size, |a, by| editor::resize(&a, by));
    on!(on_ed_pick_tab, |a, t| editor::set_tab(&a, t));
    on!(on_ed_saved, |a| reload(&a));
    on!(on_ed_search, |a| editor::search(&a));
    on!(on_ed_choose, |a, i| editor::choose(&a, i as usize));
    on!(on_ed_own, |a| editor::own_poster(&a));
    on!(on_ed_back, |a| editor::back(&a));
    on!(on_ed_step, |a, x, y| editor::step(&a, x, y));
    on!(on_ed_zoom, |a, by| editor::zoom(&a, by));
    on!(on_ed_reset, |a| { editor::reset(&a); reload(&a) });
    on!(on_ed_save, |a| if editor::save(&a) { reload(&a) });
    on!(on_ed_confirm, |a| if editor::confirm(&a) { reload(&a) });

    let w = app.as_weak();
    app.on_sgdb_save(move || {
        let Some(app) = w.upgrade() else { return };
        match store::set("sgdb_key", app.get_sgdb_key().trim()) {
            Ok(()) => app.set_status("Saved. Go to library to load the new art.".into()),
            Err(e) => app.set_status(e.into()),
        }
    });

    let w = app.as_weak();
    app.on_itch_sync(move || {
        let Some(app) = w.upgrade() else { return };
        let key = app.get_itch_key().trim().to_string();
        if key.is_empty() {
            return app.set_status("Paste your itch.io API key first.".into());
        }
        job(w.clone(), move || {
            let games = itch::owned(&key)?;
            store::set("itch_key", &key)?;
            Ok(games)
        });
    });

    let w = app.as_weak();
    app.on_open_url(move |url| {
        if let (Some(app), Err(e)) = (w.upgrade(), open(&url)) {
            app.set_status(e.into());
        }
    });
    let w = app.as_weak();
    app.on_local_only(move || {
        if let Some(app) = w.upgrade() {
            let _ = store::set("onboarded", "1");
            show_library(&app);
        }
    });
    let w = app.as_weak();
    app.on_move(move |by| {
        if let Some(app) = w.upgrade() {
            step(&app, by);
        }
    });
    let w = app.as_weak();
    app.on_launch(move || {
        let Some(app) = w.upgrade() else { return };
        if let Some(g) = STATE.with_borrow(|s| s.games.get(s.index).cloned()) {
            sound::confirm();
            match open(&g.target) {
                Ok(()) => app.set_status(format!("Opening {}…", g.title).into()),
                Err(e) => app.set_status(e.into()),
            }
        }
    });

    if store::get("onboarded").is_some() {
        show_library(&app);
    }

    // Controller polling and clock.
    let mut pad = gilrs::Gilrs::new().ok();
    let w = app.as_weak();
    let timer = slint::Timer::default();
    let mut ticks = 0u32;
    let mut stick = [false; 2];
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(app) = w.upgrade() else { return };
        if ticks % 300 == 0 {
            tick_clock(&app);
        }
        ticks = ticks.wrapping_add(1);
        let Some(pad) = pad.as_mut() else { return };
        while let Some(event) = pad.next_event() {
            let mut button = match event.event {
                gilrs::EventType::ButtonPressed(b, _) => b,
                gilrs::EventType::AxisChanged(axis, v, _) => {
                    use gilrs::{Axis, Button};
                    let (slot, low, high) = match axis {
                        Axis::LeftStickX => (0, Button::DPadLeft, Button::DPadRight),
                        Axis::LeftStickY => (1, Button::DPadDown, Button::DPadUp),
                        _ => continue,
                    };
                    // One press per push; the stick must return to the middle first.
                    let held = stick[slot];
                    stick[slot] = v.abs() > if held { 0.3 } else { 0.6 };
                    if held || !stick[slot] {
                        continue;
                    }
                    if v < 0.0 { low } else { high }
                }
                _ => continue,
            };
            if settings::value("swap") == "On" {
                button = match button {
                    gilrs::Button::South => gilrs::Button::East,
                    gilrs::Button::East => gilrs::Button::South,
                    other => other,
                };
            }
            // Ignore the pad while a game is in front.
            if !app.window().is_visible() || app.get_signing_in() {
                if button == gilrs::Button::Start && app.get_signing_in() && !app.get_busy() {
                    show_library(&app);
                }
                continue;
            }
            if app.get_editing_home() {
                match button {
                    gilrs::Button::DPadLeft => home_nudge(&app, -1, 0),
                    gilrs::Button::DPadRight => home_nudge(&app, 1, 0),
                    gilrs::Button::DPadUp => home_nudge(&app, 0, -1),
                    gilrs::Button::DPadDown => home_nudge(&app, 0, 1),
                    gilrs::Button::North => app.set_edit_target(1 - app.get_edit_target()),
                    gilrs::Button::West => app.invoke_home_reset(),
                    gilrs::Button::South => app.invoke_home_save(),
                    gilrs::Button::East => app.invoke_home_cancel(),
                    _ => {}
                }
                continue;
            }
            if app.get_editor() > 0 {
                match button {
                    gilrs::Button::DPadLeft => editor::step(&app, -1, 0),
                    gilrs::Button::DPadRight => editor::step(&app, 1, 0),
                    gilrs::Button::DPadUp => editor::step(&app, 0, -1),
                    gilrs::Button::DPadDown => editor::step(&app, 0, 1),
                    gilrs::Button::LeftTrigger if app.get_editor() == 3 => editor::resize(&app, -0.1),
                    gilrs::Button::LeftTrigger => editor::set_tab(&app, app.get_ed_tab() - 1),
                    gilrs::Button::RightTrigger if app.get_editor() == 3 => editor::resize(&app, 0.1),
                    gilrs::Button::RightTrigger => editor::set_tab(&app, app.get_ed_tab() + 1),
                    gilrs::Button::West if app.get_editor() == 3 => editor::add_logo(&app),
                    gilrs::Button::West => editor::own_poster(&app),
                    gilrs::Button::East => editor::back(&app),
                    gilrs::Button::South => {
                        if editor::confirm(&app) {
                            reload(&app);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if app.get_in_settings() {
                let tab = app.get_tab();
                match button {
                    gilrs::Button::DPadLeft => nav(&app, -1, 0),
                    gilrs::Button::DPadRight => nav(&app, 1, 0),
                    gilrs::Button::South => nav(&app, 2, 0),
                    gilrs::Button::DPadUp => nav(&app, 0, -1),
                    gilrs::Button::DPadDown => nav(&app, 0, 1),
                    gilrs::Button::LeftTrigger => pick_tab(&app, tab - 1),
                    gilrs::Button::RightTrigger => pick_tab(&app, tab + 1),
                    gilrs::Button::East | gilrs::Button::Start => {
                        sound::back();
                        app.set_in_settings(false);
                    }
                    _ => {}
                }
                continue;
            }
            if app.get_panel() > 0 {
                match button {
                    gilrs::Button::DPadUp => scroll(&app, -1),
                    gilrs::Button::DPadDown => scroll(&app, 1),
                    gilrs::Button::South => pick(&app, app.get_entry()),
                    gilrs::Button::East => app.set_panel(0),
                    _ => {}
                }
                continue;
            }
            match button {
                gilrs::Button::LeftTrigger2 => cycle_category(&app, -1),
                gilrs::Button::RightTrigger2 => cycle_category(&app, 1),
                gilrs::Button::Select => edit_cover(&app),
                gilrs::Button::West => open_panel(&app, 2),
                gilrs::Button::North => open_panel(&app, 1),
                gilrs::Button::DPadLeft => step(&app, -1),
                gilrs::Button::DPadRight => step(&app, 1),
                gilrs::Button::South => app.invoke_launch(),
                gilrs::Button::Start => app.invoke_open_settings(),
                _ => {}
            }
        }
    });

    sound::play(&[523.0, 659.0, 784.0]);
    let w = app.as_weak();
    slint::Timer::single_shot(Duration::from_millis(1600), move || {
        if let Some(app) = w.upgrade() {
            app.set_splash(false);
        }
    });
    // Ask before the window is shown and again after, as some compositors ignore the first.
    if !std::env::args().any(|a| a == "--windowed") {
        app.window().set_fullscreen(true);
        for delay in [150, 700] {
            let weak = app.as_weak();
            slint::Timer::single_shot(Duration::from_millis(delay), move || {
                if let Some(app) = weak.upgrade() {
                    app.window().set_fullscreen(true);
                }
            });
        }
    }
    app.run()?;
    media::stop();
    Ok(())
}
