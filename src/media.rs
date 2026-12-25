//! Custom wallpapers: stills via `image`, GIF and video frames decoded by ffmpeg.
use crate::{art::Pixels, store, ui::App};
use slint::{Image, Weak};
use std::{fs, io::Read, path::{Path, PathBuf}, process::{Child, Command, Stdio}, thread};
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc, Mutex};

static TURN: AtomicU64 = AtomicU64::new(0);
static CHILD: Mutex<Option<Child>> = Mutex::new(None);

pub fn folder() -> PathBuf {
    let d = store::dir().join("wallpapers");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn list() -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort();
    all
}

pub fn current() -> Option<PathBuf> {
    store::get("custom_wallpaper").map(PathBuf::from).filter(|p| p.is_file())
}

/// Copies a file into the library without overwriting an earlier one.
pub fn add(source: &Path) -> Result<PathBuf, String> {
    let name = source.file_name().ok_or("Not a file")?.to_string_lossy().into_owned();
    let mut target = folder().join(&name);
    let mut n = 1;
    while target.exists() {
        target = folder().join(format!("{n}-{name}"));
        n += 1;
    }
    fs::copy(source, &target).map_err(|e| e.to_string())?;
    Ok(target)
}

pub fn stop() {
    TURN.fetch_add(1, Ordering::SeqCst);
    if let Some(mut child) = CHILD.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn show(app: &App, frame: Pixels) {
    app.set_custom_wall(Image::from_rgba8(frame));
    app.set_has_wall(true);
}

/// Shows the selected wallpaper, or returns to game art if there is none.
pub fn play(weak: Weak<App>) {
    stop();
    let Some(path) = current() else {
        if let Some(app) = weak.upgrade() {
            app.set_has_wall(false);
        }
        return;
    };
    let turn = TURN.load(Ordering::SeqCst);
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) {
        thread::spawn(move || {
            let Ok(img) = image::open(&path) else { return };
            let rgba = img.thumbnail(2560, 2560).to_rgba8();
            let frame = Pixels::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
            let _ = weak.upgrade_in_event_loop(move |app| {
                if TURN.load(Ordering::SeqCst) == turn {
                    show(&app, frame);
                }
            });
        });
        return;
    }
    let child = Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-re", "-stream_loop", "-1", "-i"])
        .arg(&path)
        .args(["-an", "-vf", "scale=1280:720:force_original_aspect_ratio=increase,crop=1280:720,fps=24",
               "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let fail = |app: App| app.set_status("Couldn't play that wallpaper. Is ffmpeg installed?".into());
    let Ok(mut child) = child else {
        if let Some(app) = weak.upgrade() {
            fail(app);
        }
        return;
    };
    let Some(mut out) = child.stdout.take() else { return };
    *CHILD.lock().unwrap() = Some(child);
    thread::spawn(move || {
        let busy = Arc::new(AtomicBool::new(false));
        let mut bytes = vec![0u8; 1280 * 720 * 4];
        let mut frames = 0u64;
        while TURN.load(Ordering::SeqCst) == turn && out.read_exact(&mut bytes).is_ok() {
            frames += 1;
            // Drop frames rather than queueing them if the UI falls behind.
            if busy.swap(true, Ordering::SeqCst) {
                continue;
            }
            let frame = Pixels::clone_from_slice(&bytes, 1280, 720);
            let busy = busy.clone();
            let _ = weak.upgrade_in_event_loop(move |app| {
                if TURN.load(Ordering::SeqCst) == turn {
                    show(&app, frame);
                }
                busy.store(false, Ordering::SeqCst);
            });
        }
        if frames == 0 && TURN.load(Ordering::SeqCst) == turn {
            let _ = weak.upgrade_in_event_loop(fail);
        }
    });
}
