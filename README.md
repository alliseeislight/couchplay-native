<p align="center">
  <img src="assets/logo.svg" alt="CouchPlay" width="112" height="84">
</p>

<h1 align="center">CouchPlay</h1>

<p align="center">
  <strong>A console-style game launcher for your Linux living room.</strong><br>
  One curated library. Rich artwork. Built for a controller and a big screen.
</p>

<p align="center">
  <a href="#demo"><img src="https://img.shields.io/badge/demo-watch-4C8DFF?style=for-the-badge" alt="Watch the demo"></a>
  <img src="https://img.shields.io/badge/Linux-000000?style=for-the-badge&logo=linux&logoColor=white" alt="Linux">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/UI-Slint-5C4EE5?style=for-the-badge" alt="Slint UI">
  <img src="https://img.shields.io/badge/version-v17-3DDC84?style=for-the-badge" alt="Version v17">
</p>

---

## Demo

<p align="center">
  <a href="https://github.com/alliseeislight/couchplay-native/blob/master/assets/demo.mp4" title="Play the full demo with sound">
    <img src="assets/demo-preview.webp" alt="CouchPlay demo — animated preview" width="960">
  </a>
</p>

<p align="center">
  <sub>Looping preview · click to <a href="https://github.com/alliseeislight/couchplay-native/blob/master/assets/demo.mp4">watch the full 28-second demo with sound</a> or <a href="https://github.com/alliseeislight/couchplay-native/raw/master/assets/demo.mp4">download the MP4</a></sub>
</p>

> [!TIP]
> GitHub doesn't allow inline `<video>` players in READMEs, so the looping preview above is generated from the demo itself. Click it to watch the full recording.

---

## Why CouchPlay?

Most Linux launchers are built for a desk and a mouse. CouchPlay is built for the other room in the house: a ten-foot interface that feels like a console dashboard, navigated entirely with a gamepad, with every game you own gathered in one row.

| | |
| :--- | :--- |
| **Controller-first** | Full gamepad navigation out of the box, with optional Circle-to-confirm for PlayStation layouts. Keyboard and mouse work too. |
| **One library, many sources** | Steam installed & owned games, non-Steam shortcuts, Linux `.desktop` games (native, Lutris, Heroic, Flatpak), and itch.io. |
| **Artwork that matters** | High-resolution hero backdrops, posters and title logos, custom Steam grid art, optional SteamGridDB integration, and a built-in cover editor. |
| **Living-room polish** | Animated card focus, cross-fading wallpapers, synthesised UI sounds, clock & date, fullscreen by default, and a one-key rest mode. |
| **Your Steam world** | Profile & avatar, playtime, friends list, online status, Steam chat, and achievement progress right on the game screen. |
| **Make it yours** | Two home layouts (Classic / PS5), 9 accent colours, adjustable card size, spacing, blur, dimming, animations, and more — all live-previewed. |
| **Local & private** | Settings, library and API keys live in a single owner-only SQLite database on your machine. No account, no telemetry. |

> [!NOTE]
> CouchPlay is a **launcher**, not a game store or emulator frontend. Launching a game hands off to Steam, `gio launch`, or your browser via `xdg-open`.

---

## Contents

- [Requirements](#requirements)
- [Install](#install)
- [First-time setup](#first-time-setup)
- [Updating](#updating)
- [Controls](#controls)
- [Customization](#customization)
- [Artwork & the Cover Editor](#artwork--the-cover-editor)
- [Where things are stored](#where-things-are-stored)
- [Troubleshooting](#troubleshooting)
- [Development](#development)

---

## Requirements

- **Linux** with a graphical session (X11 or Wayland)
- **Rust & Cargo** to build from source ([rustup.rs](https://rustup.rs))
- `gio` (for launching `.desktop` entries) and `xdg-open` (for `steam://` and web links) — included on most desktop distributions
- Optional: `systemctl` for **Enter rest mode**, a Bluetooth/USB gamepad via [gilrs](https://crates.io/crates/gilrs), and an internet connection for syncing libraries and downloading artwork

Internet is optional. Installed Steam games and local `.desktop` games work completely offline using Steam's local files and cached art.

---

## Install

Clone the repository and run the installer:

```bash
git clone https://github.com/alliseeislight/couchplay-native.git
cd couchplay-native
./install.sh
```

The installer builds the optimized binary and registers the app with your desktop:

| Installed item | Location |
| :--- | :--- |
| Binary | `~/.local/bin/couchplay-native` |
| Icon | `~/.local/share/icons/hicolor/scalable/apps/couchplay-native.svg` |
| Desktop entry | `~/.local/share/applications/couchplay-native.desktop` |

Make sure `~/.local/bin` is in your `PATH` if you plan to launch it from a terminal.

### Launch

- **Desktop launcher:** search for **CouchPlay** in your application menu
- **Terminal:** `couchplay-native`
- **Windowed mode:** `couchplay-native --windowed` (also toggle fullscreen anytime with `F11`)

### Build without installing

```bash
cargo build --release
./target/release/couchplay
```

### Uninstall

```bash
rm -f ~/.local/bin/couchplay-native \
      ~/.local/share/icons/hicolor/scalable/apps/couchplay-native.svg \
      ~/.local/share/applications/couchplay-native.desktop
update-desktop-database ~/.local/share/applications 2>/dev/null || true

# Optional: also delete your library, settings, API keys and cached artwork
rm -rf ~/.local/share/couchplay
```

---

## First-time setup

On first launch you'll see the **Sign in to your game accounts** screen. Every step is optional — click **Go to library** (or press `Start` on a controller) to jump straight in with your local games. You can come back any time via **Settings → System → Game accounts**.

| Service | What it unlocks | How to connect |
| :--- | :--- | :--- |
| **Steam sign-in** | Your SteamID, avatar, local friends and achievement lookup | Click **Sign in with Steam**. Your browser opens Steam's official OpenID page; CouchPlay verifies the reply on a local loopback port. **Your Steam password is never stored.** |
| **Steam Web API key** | Full owned-game library, playtime, friend online status & "Playing …" | Get a free key at [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey), paste it in, then click **Load Steam library**. Set *Game details* and *Friends list* to **Public** in your Steam privacy settings. |
| **itch.io API key** | Your itch.io owned games and covers | Get a key at [itch.io/user/settings/api-keys](https://itch.io/user/settings/api-keys), paste it in, then click **Load itch.io library**. |
| **SteamGridDB key** (optional) | Square grid art and name search in the cover editor | Get a free key at [steamgriddb.com/profile/preferences/api](https://www.steamgriddb.com/profile/preferences/api), paste it in and click **Save**. |

> [!TIP]
> You don't need *any* API key to see your installed Steam games. CouchPlay scans Steam's library folders (`appmanifest_*.acf`), Steam shortcuts (`shortcuts.vdf`), playtime (`localconfig.vdf`), and game `.desktop` files on every launch. Adding the Web API key simply adds your full owned library and online profile features.

Steam's cache is checked in the standard locations, including `.local/share/Steam`, `.steam/steam`, and the Flatpak Steam installation.

> [!IMPORTANT]
> Epic Games, GOG, Amazon, Ubisoft, EA and Battle.net sign-in is **not built yet**. Games from those platforms can still be added if they appear as a `.desktop` entry in the `Game` category or as a Steam shortcut.

---

## Updating

CouchPlay installs straight from `master`, so updating is two commands:

```bash
cd couchplay-native
git pull --ff-only
./install.sh
```

Then restart CouchPlay (via **Settings → System → Close CouchPlay**, or simply relaunch it). Your library, artwork, keys and settings in `~/.local/share/couchplay` are preserved.

To see what changed between releases:

```bash
git log --oneline
```

> [!NOTE]
> If you've edited files in the checkout, run `git status` first and stash or commit your changes before `git pull --ff-only`.

---

## Controls

### Controller

Buttons use standard SDL/gilrs naming; PlayStation and Xbox equivalents are shown below.

| Action | PlayStation | Xbox | Notes |
| :--- | :--- | :--- | :--- |
| Browse games / adjust a setting | `D-Pad ← →` | `D-Pad ← →` | Smoothly animates card focus |
| Move highlight / scroll list | `D-Pad ↑ ↓` | `D-Pad ↑ ↓` | Settings, panels and cover editor |
| Switch settings / editor tabs | `L1` / `R1` | `LB` / `RB` | In the editor, `L1`/`R1` resize the logo on the Logo tab |
| Launch / confirm | `✕ Cross` | `A` | Becomes `○ Circle` / `B` when **Use Circle to confirm** is On |
| Back / close | `○ Circle` | `B` | Closes settings, panels, or the editor |
| Friends panel | `△ Triangle` | `Y` | Select a friend to open Steam chat |
| Achievements panel | `□ Square` | `X` | Unlocked achievements & completion % |
| Cover editor | `Select` | `View` | Opens artwork editor for the selected game |
| Settings | `Start` | `Menu` | On the sign-in screen, `Start` goes to the library |

### Keyboard & mouse

| Key | Action |
| :--- | :--- |
| `←` / `→` | Browse games · adjust settings |
| `Enter` | Launch game · confirm / toggle setting |
| `c` | Open cover editor |
| `f` | Friends panel |
| `t` | Achievements panel |
| `s` or `Esc` | Open settings · close settings/panels |
| `q` / `e` | Previous / next tab (in settings or cover editor) |
| `↑` / `↓` | Move highlight in settings, panels and editor |
| `F11` | Toggle fullscreen |
| Mouse | Click top-bar tabs, the **Play** button, settings options and sliders, panels, and all cover editor tools |

---

## Customization

Press `Start` / `Menu` or `s` to open **Settings**. Six tabs, all changes saved instantly:

<details>
<summary><strong>Appearance</strong> — layout, colour, cards & motion</summary>

| Setting | Options |
| :--- | :--- |
| Home layout | Classic, PS5 (default) |
| Moving background | On / Off |
| Accent colour | White (default), Blue, Red, Green, Purple, Pink, Orange, Yellow, Cyan |
| Game card shape | Square (default), Tall |
| Game card size | 60–160 % (default 100 %) |
| Card spacing | 4–40 px (default 12 px) |
| Corner roundness | 0–30 px (default 10 px) |
| Background dimming | 0–100 % (default 80 %) |
| Background blur | 0–10 px (default 0) |
| Animation time | 0–600 ms (default 250 ms) |

</details>

<details>
<summary><strong>Home screen</strong> — row, titles & sorting</summary>

| Setting | Options |
| :--- | :--- |
| Game row height | 10–68 % (default 54 %) |
| Game title size | 14–40 px (default 21 px) |
| Sort library by | Name (default), Most played, Source |
| Game title | On / Off |
| Playtime and achievements | On / Off |
| Button hints | On / Off |

</details>

<details>
<summary><strong>Sound, Screen and time, Controller</strong></summary>

| Tab | Setting | Options |
| :--- | :--- | :--- |
| Sound | Interface volume | 0–100 % (default 60 %) |
| Screen and time | Full screen | On (default) / Off |
| Screen and time | Clock | On / Off |
| Screen and time | Time format | 24-hour (default) / 12-hour |
| Screen and time | Date | On / Off |
| Controller | Use Circle to confirm | Off (default) / On — swaps `✕` and `○` |

</details>

<details>
<summary><strong>System</strong> — actions</summary>

| Action | What it does |
| :--- | :--- |
| Game accounts | Return to the Steam / itch.io / SteamGridDB sign-in screen |
| Rescan for games | Rebuild the library from Steam and local `.desktop` entries |
| Enter rest mode | Suspends the system with `systemctl suspend` |
| Close CouchPlay | Exits the app |

</details>

Sliders show a **live preview** of the home screen for a moment while you drag them, then the settings overlay fades back in.

---

## Artwork & the Cover Editor

Artwork is resolved in this order, and cached locally so scrolling stays fast:

1. Art you picked in the **Cover Editor**
2. Your custom Steam grid files (`<appid>p.png`, `<appid>_hero.png`, `<appid>_square.png`)
3. Steam's CDN (2× where available) and Steam store assets
4. SteamGridDB (when an API key is configured)
5. itch.io cover URLs

For square cards without a dedicated grid, CouchPlay composes one from the game's hero art and transparent title logo, or falls back to the full poster over a blurred copy of itself.

### Cover Editor

Select a game and press `Select` / `View` (or `c`) to open the editor. It has four tabs:

| Tab | Aspect ratio |
| :--- | :--- |
| Home card | 1 : 1 |
| Background | 16 : 9 |
| Poster | 2 : 3 |
| Logo | Transparent title logo overlay |

- **Search** SteamGridDB by name (or use Steam's own images directly), or **Upload file** to use any image from disk
- **Drag to pan**, use **Zoom +/−** to crop, and **Add logo** to place, drag, resize or remove a transparent logo overlay
- **Use current art** picks the existing automatic artwork; **Automatic** resets a slot back to CouchPlay's default

---

## Where things are stored

| Path | Contents |
| :--- | :--- |
| `~/.local/share/couchplay/library.db` | Library, all settings and API keys — created with mode `0600` (owner read/write only) |
| `~/.local/share/couchplay/art/` | Downloaded and custom-selected artwork cache |
| `~/.local/bin/couchplay-native` | Installed executable |
| `~/.local/share/applications/couchplay-native.desktop` | Desktop launcher |

Nothing is uploaded or synced to a CouchPlay server. Deleting `~/.local/share/couchplay` resets the app to a clean first-run state.

---

## Troubleshooting

| Symptom | What to try |
| :--- | :--- |
| **"No games found"** | Open **Settings → System → Rescan for games**. Confirm your Steam installation is in a standard location, or that your other games have a `.desktop` file with `Categories=Game`. |
| **"Steam refused the request. Check your API key and connection."** | Verify the Web API key at [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) and check your connection. Make sure *Game details* is **Public**. (Raw error URLs containing your key are deliberately hidden.) |
| **"Steam returned no games"** | Your Steam game details are private — set *Game details* to **Public** and sync again. |
| **Friends or achievements are empty** | Sign in with Steam, add a Web API key, and set *Friends list* and *Game details* to **Public**. Achievements only appear for games that have Steam stats. |
| **Blank covers / wallpapers** | First-time artwork needs internet, or add a SteamGridDB key. For a specific game, open the Cover Editor and choose **Automatic** to refresh. Cached files are in `~/.local/share/couchplay/art/`. |
| **Games won't launch** | `gio launch` handles `.desktop` entries and `xdg-open` handles `steam://` links — make sure both are installed. Check the `Exec=` line of a custom `.desktop` file. |
| **Controller isn't responding** | Check the pad is paired/connected and readable via `/dev/input/event*` (membership in the `input` group may be needed). Disable Steam Input for CouchPlay if Steam is intercepting the buttons. |
| **Rest mode doesn't work** | **Enter rest mode** calls `systemctl suspend`; your session needs permission to suspend via logind/polkit. |
| **Too much or too little fullscreen** | Press `F11` to toggle fullscreen, or start with `couchplay-native --windowed` and set **Screen and time → Full screen** to Off. |
| **No UI sounds** | Check **Sound → Interface volume** and your system's audio output (PipeWire/PulseAudio). |

---

## Development

```bash
cargo build          # debug build
cargo run            # run from source
cargo build --release # optimized build
./install.sh         # build + install into ~/.local
```

| Module | Responsibility |
| :--- | :--- |
| `src/main.rs` | App state, navigation, controller polling, async loading |
| `src/ui.rs` | Slint UI markup, keyboard shortcuts, layouts and panels |
| `src/settings.rs` | Settings schema, defaults, tabs and persistence |
| `src/store.rs` | SQLite database, game model and data paths |
| `src/steam.rs` | Steam install scanning, OpenID sign-in, owned games API |
| `src/local.rs` | Steam shortcuts, `.desktop` games and offline playtime |
| `src/itch.rs` | itch.io owned games API |
| `src/profile.rs` | Steam profile, friends, playtime, achievements, store info |
| `src/art.rs` | Artwork resolution, caching, resizing and square tile composition |
| `src/editor.rs` | Cover editor, SteamGridDB search, cropping and logo placement |
| `src/sound.rs` | Synthesised UI blips and click sound |

Issues and pull requests are welcome.

---

<p align="center">
  <sub>Built with <a href="https://www.rust-lang.org">Rust</a> and <a href="https://slint.dev">Slint</a> · Made for the couch.<br>
  No license file has been specified for this repository yet.</sub>
</p>
