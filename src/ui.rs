slint::slint! {
import { LineEdit, Button } from "std-widgets.slint";

export struct Tile { title: string, cover: image, has-cover: bool }

export struct Row { label: string, value: string }

export struct Setting { label: string, value: string, kind: int, frac: float }

export component App inherits Window {
    title: "CouchPlay";
    preferred-width: 1280px;
    preferred-height: 720px;
    background: #07090f;

    in-out property <bool> signing-in: true;
    in-out property <bool> busy;
    in-out property <string> status;
    in-out property <string> steam-key;
    in-out property <string> itch-key;
    in-out property <string> sgdb-key;
    callback sgdb-save();
    callback next-cover();
    in-out property <string> steam-state: "Not signed in";
    in property <[Tile]> tiles;
    in property <int> selected;
    in property <string> heading;
    in property <string> detail;
    in property <string> clock;
    in property <image> wall-a;
    in property <image> wall-b;
    in property <bool> show-a;

    in property <[Setting]> rows;
    in property <bool> preview;
    in property <bool> ps5: true;
    in property <bool> moving: true;
    in property <bool> splash: true;
    in property <image> game-logo;
    property <float> drift: moving ? (sin(animation-tick() / 45s * 360deg) + 1) / 2 : 0;
    callback slide(int, float);
    in property <[string]> tabs;
    in-out property <bool> in-settings;
    in property <int> tab;
    in property <int> cursor;
    in property <color> accent: white;
    in property <float> row-pos: 0.54;
    in property <length> gap: 12px;
    in property <length> title-size: 21px;
    in property <bool> show-info: true;
    in property <length> card: 140px;
    in property <length> corner: 10px;
    in property <duration> speed: 180ms;
    in property <float> dim: 1;
    in property <bool> show-title: true;
    in property <bool> show-hints: true;
    in property <string> date;

    in property <image> logo;
    in property <image> gear-icon;
    in property <image> chat-icon;
    in property <image> trophy-icon;
    in property <image> avatar;
    in property <string> user: "Sign in";
    in property <bool> square: true;
    in property <[Row]> stats;
    in property <image> cross-icon;
    in property <image> square-icon;
    in property <image> triangle-icon;
    in property <image> options-icon;
    in property <[Row]> entries;
    in property <int> entry;
    in property <int> panel;
    callback open-panel(int);
    callback close-panel();
    callback pick(int);
    callback scroll(int);
    callback open-settings();
    callback pick-tab(int);
    callback change(int, int);
    callback nav(int, int);
    callback toggle-full();
    callback steam-sign-in();
    callback steam-sync();
    callback itch-sync();
    callback open-url(string);
    callback local-only();
    callback move(int);
    callback launch();

    Image { x: -parent.width * 0.025 * drift; y: -parent.height * 0.025 * drift; width: parent.width * (1 + 0.05 * drift); height: parent.height * (1 + 0.05 * drift); source: wall-a; image-fit: cover;
        opacity: show-a ? 1 : 0; animate opacity { duration: speed * 2.5; } }
    Image { x: -parent.width * 0.025 * drift; y: -parent.height * 0.025 * drift; width: parent.width * (1 + 0.05 * drift); height: parent.height * (1 + 0.05 * drift); source: wall-b; image-fit: cover;
        opacity: show-a ? 0 : 1; animate opacity { duration: speed * 2.5; } }
    Rectangle { background: @linear-gradient(180deg, #05070d99 0%, #05070d00 30%, #05070d22 65%, #05070df0 100%); opacity: dim; }

    keys := FocusScope {
        key-pressed(e) => {
            if (signing-in) { return reject; }
            if (e.text == Key.F11) { root.toggle-full(); }
            else if (in-settings) {
                if (e.text == Key.LeftArrow) { root.nav(-1, 0); }
                else if (e.text == Key.RightArrow) { root.nav(1, 0); }
                else if (e.text == Key.Return) { root.nav(2, 0); }
                else if (e.text == Key.UpArrow) { root.nav(0, -1); }
                else if (e.text == Key.DownArrow) { root.nav(0, 1); }
                else if (e.text == "q") { root.pick-tab(root.tab - 1); }
                else if (e.text == "e") { root.pick-tab(root.tab + 1); }
                else if (e.text == Key.Escape) { root.in-settings = false; }
                else { return reject; }
            }
            else if (panel > 0) {
                if (e.text == Key.UpArrow) { root.scroll(-1); }
                else if (e.text == Key.DownArrow) { root.scroll(1); }
                else if (e.text == Key.Return) { root.pick(root.entry); }
                else if (e.text == Key.Escape) { root.close-panel(); }
                else { return reject; }
            }
            else if (e.text == "c") { root.next-cover(); }
            else if (e.text == "f") { root.open-panel(1); }
            else if (e.text == "t") { root.open-panel(2); }
            else if (e.text == Key.LeftArrow) { root.move(-1); }
            else if (e.text == Key.RightArrow) { root.move(1); }
            else if (e.text == Key.Return) { root.launch(); }
            else if (e.text == "s" || e.text == Key.Escape) { root.open-settings(); }
            else { return reject; }
            accept
        }
    }
    changed signing-in => { if (!signing-in) { keys.focus(); } }
    init => { if (!signing-in) { keys.focus(); } }

    if signing-in: Rectangle {
        background: #07090fee;
        VerticalLayout {
            alignment: center;
            spacing: 14px;
            padding-left: max(40px, (root.width - 720px) / 2);
            padding-right: max(40px, (root.width - 720px) / 2);
            Text { text: "Sign in to your game accounts"; font-size: 32px; color: white; }

            Text { text: "Steam: " + steam-state; font-size: 20px; color: white; }
            HorizontalLayout { spacing: 8px;
                Button { text: "Sign in with Steam"; enabled: !busy; clicked => { root.steam-sign-in(); } }
                Button { text: "Get Web API key"; clicked => { root.open-url("https://steamcommunity.com/dev/apikey"); } }
            }
            HorizontalLayout { spacing: 8px;
                LineEdit { placeholder-text: "Paste Steam Web API key"; input-type: password; text <=> root.steam-key; }
                Button { text: "Load Steam library"; enabled: !busy; clicked => { root.steam-sync(); } }
            }

            Text { text: "itch.io"; font-size: 20px; color: white; }
            HorizontalLayout { spacing: 8px;
                LineEdit { placeholder-text: "Paste itch.io API key"; input-type: password; text <=> root.itch-key; }
                Button { text: "Get key"; clicked => { root.open-url("https://itch.io/user/settings/api-keys"); } }
                Button { text: "Load itch.io library"; enabled: !busy; clicked => { root.itch-sync(); } }
            }

            Text { text: "SteamGridDB (square cover art)"; font-size: 20px; color: white; }
            HorizontalLayout { spacing: 8px;
                LineEdit { placeholder-text: "Paste SteamGridDB API key"; input-type: password; text <=> root.sgdb-key; }
                Button { text: "Get free key"; clicked => { root.open-url("https://www.steamgriddb.com/profile/preferences/api"); } }
                Button { text: "Save"; clicked => { root.sgdb-save(); } }
            }

            Text { text: "Epic, GOG, Amazon, Ubisoft, EA and Battle.net sign-in: not built yet.";
                color: #8b93a7; wrap: word-wrap; }
            Text { text: status; color: #ffd479; wrap: word-wrap; }
            Button { text: "Go to library"; enabled: !busy; clicked => { root.local-only(); } }
        }
    }

    if !signing-in: Rectangle {
        property <float> k: root.width / 1280px;
        property <length> cw: card * k * (square ? 0.87 : 0.8) * (ps5 ? 0.82 : 1);
        property <length> bw: cw * 1.28;
        property <float> ratio: square ? 1 : 1.5;
        property <length> sy: ps5 ? 96px : self.height * row-pos;
        property <length> left: self.width * 0.098;
        property <length> ty: sy + bw * ratio + 8px;

        Image { x: 32px; y: 22px; width: 56px; height: 42px; source: logo; colorize: accent; }
        HorizontalLayout { x: 120px; y: 24px; height: 36px; width: self.preferred-width; spacing: 12px;
            for n[i] in ["Store", "Games"]: Rectangle {
                width: 100px; border-radius: 18px; background: i == 1 ? #ffffff26 : transparent;
                Text { text: n; color: white; font-size: 17px; }
                TouchArea { clicked => {
                    if (i == 0) { root.open-url("steam://store"); }
                    keys.focus();
                } }
            }
        }
        HorizontalLayout { x: parent.width - self.preferred-width - 32px; y: 24px; height: 36px; spacing: 20px;
            for icon[i] in [gear-icon, chat-icon, trophy-icon]: Rectangle {
                width: 26px;
                Image { width: 24px; height: 24px; source: icon; colorize: white; }
                TouchArea { clicked => {
                    if (i == 0) { root.open-settings(); } else { root.open-panel(i); }
                    keys.focus();
                } }
            }
            Rectangle { width: 34px;
                Rectangle { width: 34px; height: 34px; border-radius: 17px; clip: true; background: #2a3348;
                    Image { width: 100%; height: 100%; source: avatar; }
                }
                TouchArea { clicked => { root.open-panel(0); } }
            }
            Text { text: user; color: white; font-size: 16px; vertical-alignment: center; }
            Text { text: clock; color: white; font-size: 16px; vertical-alignment: center; }
        }
        Text { x: parent.width - self.width - 32px; y: 66px; text: date; font-size: 14px; color: #c5cbda; }

        for t[i] in root.tiles: Rectangle {
            property <bool> on: i == root.selected;
            x: left + (i - root.selected) * (cw + gap * k) + (i > root.selected ? bw - cw : 0px);
            y: sy + (on || ps5 ? 0px : (bw - cw) * ratio / 2);
            width: on ? bw : cw;
            height: self.width * ratio;
            background: #1a2030;
            border-radius: corner;
            border-width: on ? 3px : 0px;
            border-color: accent;
            drop-shadow-blur: on ? 26px : 0px;
            drop-shadow-color: accent.with-alpha(0.55);
            clip: true;
            animate x, y, width, border-width, drop-shadow-blur { duration: speed; easing: cubic-bezier(0.22, 1, 0.36, 1); }
            if t.has-cover: Image { width: 100%; height: 100%; source: t.cover; image-fit: cover; }
            if !t.has-cover: Text { width: parent.width - 16px; height: 100%; x: 8px; text: t.title;
                color: white; wrap: word-wrap; horizontal-alignment: center; vertical-alignment: center; }
        }

        if show-title && !ps5: Text { x: left; y: ty + 4px; text: heading; font-size: title-size * k; color: white; }
        for r[i] in root.stats: Rectangle {
            visible: show-info;
            x: ps5 ? parent.width - (root.stats.length - i) * 172px * k - 32px : left + i * 130px * k;
            y: ps5 ? parent.height - 150px * k : ty + title-size * k + 20px;
            width: ps5 ? 160px * k : 120px * k; height: ps5 ? 70px * k : 42px * k;
            background: ps5 ? #1a2236b3 : transparent; border-radius: 10px; clip: ps5;
            Text { x: ps5 ? 12px * k : 0; y: ps5 ? 12px * k : 0; text: r.label; color: #aeb6c8; font-size: 11px * k; }
            Text { x: ps5 ? 12px * k : 0; y: ps5 ? 34px * k : 16px * k; text: r.value; color: white; font-size: 17px * k; }
        }
        if ps5 && show-title: Text { x: left + bw + 16px * k; y: sy + bw * ratio - self.height - 4px;
            text: heading; color: white; font-size: title-size * k; font-weight: 300; }
        if ps5: Image { x: left; y: parent.height - 330px * k; width: 340px * k; height: 150px * k;
            source: game-logo; image-fit: contain; }
        if ps5: Rectangle { x: left; y: parent.height - 150px * k; width: 210px * k; height: 48px * k;
            border-radius: self.height / 2; background: play.has-hover ? accent : white;
            Text { text: "Play"; color: #10141f; font-size: 19px * k; font-weight: 600; }
            play := TouchArea { clicked => { root.launch(); keys.focus(); } }
        }
        if show-hints: HorizontalLayout { x: 32px; y: parent.height - 38px; height: 24px; spacing: 28px;
            width: self.preferred-width;
            for h[i] in [{ img: cross-icon, t: "Play" }, { img: square-icon, t: "Achievements" },
                         { img: triangle-icon, t: "Friends" }, { img: options-icon, t: "Options" }]:
                HorizontalLayout { spacing: 8px;
                    Image { width: 22px; height: 22px; source: h.img; colorize: white; }
                    Text { text: h.t; color: white; font-size: 13px; vertical-alignment: center; }
                }
        }
        Text { x: parent.width - self.width - 32px; y: parent.height - 32px; text: status; color: #ffd479; }
    }

    if panel > 0 && !signing-in: Rectangle {
        x: parent.width - 420px; width: 420px; background: #0a0e18f5;
        TouchArea { }
        Text { x: 24px; y: 24px; text: panel == 1 ? "Friends" : "Achievements"; font-size: 24px; color: white; }
        Button { x: 310px; y: 22px; text: "Close"; clicked => { root.close-panel(); keys.focus(); } }
        for r[i] in root.entries: Rectangle {
            x: 16px; y: 80px + (i - max(0, root.entry - 6)) * 56px; width: 388px; height: 52px;
            visible: i >= root.entry - 6 && self.y < root.height - 50px;
            border-radius: 8px; background: i == root.entry ? #ffffff1f : transparent;
            VerticalLayout { padding-left: 12px; alignment: center;
                Text { text: r.label; color: white; font-size: 16px; overflow: elide; }
                Text { text: r.value; color: accent; font-size: 12px; }
            }
            TouchArea { clicked => { root.pick(i); keys.focus(); } }
        }
    }

    if in-settings && !signing-in: Rectangle {
        Rectangle {
            opacity: preview ? 0 : 1;
            animate opacity { duration: 180ms; }
            background: @linear-gradient(160deg, #101a33f7 0%, #05070df7 70%);
            TouchArea { }
            Text { x: 64px; y: 36px; text: "Settings"; font-size: 34px; font-weight: 300; color: white; }
            Button { x: parent.width - 150px; y: 36px; text: "Close"; clicked => { root.in-settings = false; keys.focus(); } }
            Rectangle { x: 64px; y: 92px; width: parent.width - 128px; height: 1px; background: #ffffff26; }
            for name[i] in root.tabs: Rectangle {
                x: 64px; y: 116px + i * 54px; width: 220px; height: 46px; border-radius: 6px;
                background: i == root.tab ? #ffffff1c : transparent;
                Text { x: 16px; height: 100%; vertical-alignment: center; text: name; font-size: 17px;
                    color: i == root.tab ? white : #98a2ba; }
                Rectangle { x: 0; y: 10px; width: 3px; height: 26px; background: i == root.tab ? accent : transparent; }
                TouchArea { clicked => { root.pick-tab(i); keys.focus(); } }
            }
            for r[i] in root.rows: Rectangle {
                x: 320px; y: 116px + i * min(60px, (root.height - 150px) / 8);
                width: root.width - 384px; height: min(54px, (root.height - 150px) / 8 - 4px);
                border-radius: 8px;
                background: i == root.cursor ? #ffffff17 : transparent;
                border-width: i == root.cursor ? 2px : 0px; border-color: white;
                Rectangle { x: 14px; y: parent.height - 1px; width: parent.width - 28px; height: 1px; background: #ffffff14; }
                Text { x: 20px; height: 100%; vertical-alignment: center; text: r.label; color: white; font-size: 17px; }
                Text { x: parent.width - self.width - (r.kind == 1 ? 78px : 20px); height: 100%; vertical-alignment: center;
                    text: r.kind == 3 ? "›" : r.kind == 0 ? "‹   " + r.value + "   ›" : r.value;
                    color: #d5dbea; font-size: 16px; }
                TouchArea { clicked => { root.change(i, 2); keys.focus(); } }
                if r.kind == 1: Rectangle { x: parent.width - 64px; y: (parent.height - 24px) / 2;
                    width: 44px; height: 24px; border-radius: 12px; background: r.value == "On" ? #2f7cf6 : #4a5268;
                    Rectangle { x: r.value == "On" ? 22px : 2px; y: 2px; width: 20px; height: 20px;
                        border-radius: 10px; background: white; animate x { duration: 140ms; } }
                    TouchArea { clicked => { root.change(i, 2); keys.focus(); } }
                }
                if r.kind == 2: Rectangle { x: parent.width * 0.45; width: parent.width * 0.4;
                    Rectangle { y: (parent.height - 4px) / 2; height: 4px; border-radius: 2px; background: #ffffff33; }
                    Rectangle { x: 0; y: (parent.height - 4px) / 2; height: 4px; width: parent.width * r.frac; background: accent; }
                    Rectangle { x: parent.width * r.frac - 9px; y: (parent.height - 18px) / 2; width: 18px; height: 18px;
                        border-radius: 9px; background: white; }
                    TouchArea {
                        moved => { root.slide(i, max(0, min(1, self.mouse-x / self.width))); }
                        clicked => { root.slide(i, max(0, min(1, self.mouse-x / self.width))); keys.focus(); }
                    }
                }
            }
        }
        // Live preview: everything hides except the slider being moved.
        for r[i] in root.rows: Rectangle {
            visible: preview && i == root.cursor;
            x: (root.width - 460px) / 2; y: root.height - 130px; width: 460px; height: 76px;
            border-radius: 16px; background: #0a0e18e6;
            Text { x: 24px; y: 14px; text: r.label; color: white; font-size: 15px; }
            Text { x: parent.width - self.width - 24px; y: 14px; text: r.value; color: white; font-size: 15px; }
            Rectangle { x: 24px; y: 52px; width: 412px; height: 5px; background: #ffffff33;
                Rectangle { x: 0; width: parent.width * r.frac; background: accent; }
                Rectangle { x: parent.width * r.frac - 10px; y: -7px; width: 20px; height: 20px; border-radius: 10px; background: white; }
            }
        }
    }
    // Start-up screen.
    Rectangle {
        background: @linear-gradient(160deg, #13214a 0%, #05070d 75%);
        opacity: splash ? 1 : 0;
        visible: self.opacity > 0;
        animate opacity { duration: 700ms; easing: ease-in-out; }
        Image { width: 190px; height: 142px; source: logo; colorize: white; }
        Text { y: parent.height / 2 + 96px; text: "CouchPlay"; color: white; font-size: 30px; font-weight: 300; }
    }
}
}
