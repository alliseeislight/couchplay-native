mod art;
mod itch;
mod local;
mod profile;
mod settings;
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
use ui::{App, Row, Tile};

/// Only this many tiles exist at once, however large the library is.
const WINDOW: usize = 22;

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
    row: usize,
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

fn tick_clock(app: &App) {
    let time = if settings::value("hours") == "24-hour" { "+%H:%M" } else { "+%-I:%M %p" };
    let read = |format: &str| {
        Command::new("date").arg(format).output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let show = |key: &str, format: &str| {
        SharedString::from(if settings::value(key) == "Show" { read(format) } else { String::new() })
    };
    app.set_clock(show("clock", time));
    app.set_date(show("date", "+%a %-d %b"));
}

fn apply(app: &App) {
    let v = settings::value;
    let rgb = match v("accent").as_str() {
        "Blue" => 0x4c8dff, "Red" => 0xff4d5e, "Green" => 0x3ddc84, "Purple" => 0xa970ff,
        "Pink" => 0xff6fb5, "Orange" => 0xff9a3c, "Yellow" => 0xffd84d, "Cyan" => 0x3ee6e0,
        _ => 0xffffff,
    };
    app.set_accent(slint::Color::from_argb_encoded(0xff000000 | rgb));
    app.set_card_pos(match v("cards").as_str() { "Middle" => 1, "Bottom" => 2, _ => 0 });
    app.set_card(match v("size").as_str() { "Small" => 110.0, "Large" => 180.0, "Extra large" => 220.0, _ => 140.0 });
    app.set_corner(match v("corners").as_str() { "Square" => 0.0, "Soft" => 22.0, _ => 10.0 });
    app.set_square(v("shape") == "Square");
    app.set_speed(match v("speed").as_str() { "Fast" => 90, "Slow" => 400, "Off" => 0, _ => 180 });
    app.set_dim(match v("dim").as_str() { "Light" => 0.55, "Dark" => 1.0, _ => 0.82 });
    app.set_show_title(v("title") == "Show");
    app.set_show_hints(v("hints") == "Show");
    app.window().set_fullscreen(v("fullscreen") == "On");
    tick_clock(app);

    STATE.with_borrow(|s| {
        app.set_tab(s.tab as i32);
        app.set_cursor(s.row as i32);
        let list: Vec<Row> = settings::ALL.iter().filter(|x| x.0 == s.tab)
            .map(|x| Row { label: x.2.into(), value: v(x.1).into() })
            .collect();
        app.set_rows(ModelRc::from(Rc::new(VecModel::from(list))));
    });
}

fn pick_tab(app: &App, tab: i32) {
    STATE.with_borrow_mut(|s| {
        s.tab = tab.rem_euclid(settings::TABS.len() as i32) as usize;
        s.row = 0;
    });
    apply(app);
}

/// Left/right changes the highlighted setting; up/down moves the highlight.
fn nav(app: &App, x: i32, y: i32) {
    let (tab, row) = STATE.with_borrow_mut(|s| {
        let last = rows(s.tab).len() as i32 - 1;
        s.row = (s.row as i32 + y).clamp(0, last) as usize;
        (s.tab, s.row)
    });
    if x != 0 {
        let key = rows(tab)[row];
        if key == "accounts" {
            app.set_in_settings(false);
            app.set_signing_in(true);
            return;
        }
        settings::cycle(key, x);
    }
    apply(app);
    if x != 0 && ["blur", "shape"].contains(&rows(tab)[row]) {
        render(app);
    }
}

fn render(app: &App) {
    STATE.with_borrow_mut(|s| {
        s.generation += 1;
        let generation = s.generation;
        let first = s.index.saturating_sub(1);
        let slice: Vec<Game> = s.games.iter().skip(first).take(WINDOW).cloned().collect();
        let tiles = Rc::new(VecModel::from(
            slice
                .iter()
                .map(|g| Tile { title: g.title.clone().into(), ..Default::default() })
                .collect::<Vec<_>>(),
        ));
        app.set_tiles(ModelRc::from(tiles));
        app.set_selected((s.index - first) as i32);

        let current = s.games.get(s.index).cloned();
        match &current {
            Some(g) => {
                app.set_heading(g.title.clone().into());
                let state = if g.installed { "Installed" } else { "In your library" };
                app.set_detail(format!("{}, {state}, {} of {}", g.source, s.index + 1, s.games.len()).into());
            }
            None => {
                app.set_heading("No games found".into());
                app.set_detail("Open Accounts to sign in, or install a game in Steam.".into());
            }
        }

        let time = current.as_ref().and_then(|g| s.playtime.get(&g.id))
            .map(|m| format!("{}h {}m", m / 60, m % 60))
            .unwrap_or_else(|| "Not yet".into());
        set_stats(app, vec![row("Time played", time.as_str())]);
        s.trophies = Default::default();
        if let Some(g) = current.clone() {
            let weak = app.as_weak();
            thread::spawn(move || {
                let appid = if g.source == "Steam" { Some(g.id.clone()) } else { profile::find_app(&g.title) };
                let trophies = appid.as_deref().filter(|_| g.source == "Steam").and_then(profile::trophies);
                // No achievements: show real store details instead of blanks.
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
        }

        let blur = match settings::value("blur").as_str() { "Off" => 0.0, "Strong" => 9.0, _ => 2.5 };
        let square = settings::value("shape") == "Square";
        let weak = app.as_weak();
        thread::spawn(move || {
            // Wallpaper first, then covers. Stale results are dropped.
            let px = current.as_ref().and_then(|g| art::wallpaper(g, blur));
            let _ = weak.upgrade_in_event_loop(move |app| {
                STATE.with_borrow_mut(|s| {
                    if s.generation != generation {
                        return;
                    }
                    s.show_a = !s.show_a;
                    // No art means a plain background, never the previous game's.
                    let img = px.map(Image::from_rgba8).unwrap_or_default();
                    if s.show_a {
                        app.set_wall_a(img);
                    } else {
                        app.set_wall_b(img);
                    }
                    app.set_show_a(s.show_a);
                })
            });
            for (i, g) in slice.iter().enumerate() {
                let Some(px) = art::cover(g, square) else { continue };
                let title: SharedString = g.title.clone().into();
                let _ = weak.upgrade_in_event_loop(move |app| {
                    if STATE.with_borrow(|s| s.generation) == generation {
                        let tile = Tile { title, cover: Image::from_rgba8(px), has_cover: true };
                        app.get_tiles().set_row_data(i, tile);
                    }
                });
            }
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
    if store::get("steam_id").is_none() || store::get("steam_key").is_none() {
        app.set_signing_in(true);
        app.set_status("Sign in with Steam and add your API key first.".into());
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
                render(&app);
            }
        });
    });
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
        render(app);
    }
}

fn show_library(app: &App) {
    STATE.with_borrow_mut(|s| {
        s.games = store::load();
        s.index = 0;
    });
    app.set_signing_in(false);
    render(app);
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
    app.set_itch_key(store::get("itch_key").unwrap_or_default().into());
    if store::get("steam_id").is_some() {
        app.set_steam_state("Signed in".into());
    }

    let names: Vec<SharedString> = settings::TABS.iter().map(|t| (*t).into()).collect();
    app.set_tabs(ModelRc::from(Rc::new(VecModel::from(names))));
    apply(&app);
    app.set_logo(icon(include_str!("../assets/logo.svg")));
    app.set_gear_icon(icon(include_str!("../assets/gear.svg")));
    app.set_chat_icon(icon(include_str!("../assets/chat.svg")));
    app.set_trophy_icon(icon(include_str!("../assets/trophy.svg")));
    app.set_cross_icon(icon(include_str!("../assets/cross.svg")));
    app.set_square_icon(icon(include_str!("../assets/square.svg")));
    app.set_triangle_icon(icon(include_str!("../assets/triangle.svg")));
    app.set_options_icon(icon(include_str!("../assets/options.svg")));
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
            settings::cycle("fullscreen", 1);
            apply(&app);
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
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(app) = w.upgrade() else { return };
        if ticks % 300 == 0 {
            tick_clock(&app);
        }
        ticks = ticks.wrapping_add(1);
        let Some(pad) = pad.as_mut() else { return };
        while let Some(event) = pad.next_event() {
            let gilrs::EventType::ButtonPressed(button, _) = event.event else { continue };
            // Ignore the pad while a game is in front.
            if !app.window().is_visible() || app.get_signing_in() {
                if button == gilrs::Button::Start && app.get_signing_in() && !app.get_busy() {
                    show_library(&app);
                }
                continue;
            }
            if app.get_in_settings() {
                let tab = app.get_tab();
                match button {
                    gilrs::Button::DPadLeft => nav(&app, -1, 0),
                    gilrs::Button::DPadRight | gilrs::Button::South => nav(&app, 1, 0),
                    gilrs::Button::DPadUp => nav(&app, 0, -1),
                    gilrs::Button::DPadDown => nav(&app, 0, 1),
                    gilrs::Button::LeftTrigger => pick_tab(&app, tab - 1),
                    gilrs::Button::RightTrigger => pick_tab(&app, tab + 1),
                    gilrs::Button::East | gilrs::Button::Start => app.set_in_settings(false),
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

    app.run()?;
    Ok(())
}
