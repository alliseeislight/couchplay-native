slint::slint! {
import { LineEdit, Button } from "std-widgets.slint";

export struct Tile { title: string, cover: image, has-cover: bool }

export struct Row { label: string, value: string }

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
    in-out property <string> steam-state: "Not signed in";
    in property <[Tile]> tiles;
    in property <int> selected;
    in property <string> heading;
    in property <string> detail;
    in property <string> clock;
    in property <image> wall-a;
    in property <image> wall-b;
    in property <bool> show-a;

    in property <[Row]> rows;
    in property <[string]> tabs;
    in-out property <bool> in-settings;
    in property <int> tab;
    in property <int> cursor;
    in property <color> accent: white;
    in property <int> card-pos;
    in property <length> card: 140px;
    in property <length> corner: 10px;
    in property <duration> speed: 180ms;
    in property <float> dim: 1;
    in property <bool> show-title: true;
    in property <bool> show-hints: true;
    in property <string> date;
    property <length> big: card * 1.28;
    property <length> shelf-y: card-pos == 0 ? 90px : card-pos == 1 ? (self.height - big * 1.5) / 2 - 60px : self.height - big * 1.5 - 70px;
    property <length> title-y: card-pos == 2 ? shelf-y - 110px : self.height - 190px;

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

    Image { width: 100%; height: 100%; source: wall-a; image-fit: cover;
        opacity: show-a ? 1 : 0; animate opacity { duration: speed * 2.5; } }
    Image { width: 100%; height: 100%; source: wall-b; image-fit: cover;
        opacity: show-a ? 0 : 1; animate opacity { duration: speed * 2.5; } }
    Rectangle { background: @linear-gradient(180deg, #05070d99 0%, #05070d00 30%, #05070d22 65%, #05070df0 100%); opacity: dim; }

    keys := FocusScope {
        key-pressed(e) => {
            if (signing-in) { return reject; }
            if (e.text == Key.F11) { root.toggle-full(); }
            else if (in-settings) {
                if (e.text == Key.LeftArrow) { root.nav(-1, 0); }
                else if (e.text == Key.RightArrow || e.text == Key.Return) { root.nav(1, 0); }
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

            Text { text: "Epic, GOG, Amazon, Ubisoft, EA and Battle.net sign-in: not built yet.";
                color: #8b93a7; wrap: word-wrap; }
            Text { text: status; color: #ffd479; wrap: word-wrap; }
            Button { text: "Go to library"; enabled: !busy; clicked => { root.local-only(); } }
        }
    }

    if !signing-in: Rectangle {
        property <float> k: root.width / 1280px;
        property <length> cw: card * k * (square ? 0.87 : 0.8);
        property <length> bw: cw * 1.28;
        property <float> ratio: square ? 1 : 1.5;
        property <length> sy: card-pos == 1 ? 110px : card-pos == 2 ? self.height - bw * ratio - 180px : self.height * 0.54;
        property <length> left: self.width * 0.098;
        property <length> ty: sy + bw * ratio + 8px;

        Image { x: 32px; y: 22px; width: 56px; height: 42px; source: logo; colorize: accent; }
        HorizontalLayout { x: (parent.width - self.preferred-width) / 2; y: 26px; height: 36px; spacing: 28px;
            for n[i] in ["Store", "Library", "Settings"]: Rectangle {
                width: 100px; border-radius: 18px; background: i == 1 ? #ffffff26 : transparent;
                Text { text: n; color: white; font-size: 17px; }
                TouchArea { clicked => {
                    if (i == 0) { root.open-url("steam://store"); }
                    if (i == 2) { root.open-settings(); }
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
            x: left + (i - root.selected) * (cw + 12px * k) + (i > root.selected ? bw - cw : 0px);
            y: sy + (on ? 0px : (bw - cw) * ratio / 2);
            width: on ? bw : cw;
            height: self.width * ratio;
            background: #1a2030;
            border-radius: corner;
            border-width: on ? 3px : 0px;
            border-color: accent;
            drop-shadow-blur: on ? 26px : 0px;
            drop-shadow-color: accent.with-alpha(0.55);
            clip: true;
            animate x, width { duration: speed; easing: ease-out; }
            if t.has-cover: Image { width: 100%; height: 100%; source: t.cover; image-fit: cover; }
            if !t.has-cover: Text { width: parent.width - 16px; height: 100%; x: 8px; text: t.title;
                color: white; wrap: word-wrap; horizontal-alignment: center; vertical-alignment: center; }
        }

        if show-title: Text { x: left + bw / 2 - self.width / 2; y: ty + 4px; text: heading;
            font-size: 21px * k; color: white; }
        for r[i] in root.stats: VerticalLayout {
            x: left + i * 130px * k; y: ty + 42px * k; width: i == 2 ? 420px * k : 112px * k;
            Text { text: r.label; color: #aeb6c8; font-size: 11px * k; }
            Text { text: r.value; color: white; font-size: 17px * k; overflow: elide; }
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
        background: #070a12f2;
        TouchArea { }
        Text { x: 48px; y: 28px; text: "Settings"; font-size: 30px; color: white; }
        Button { x: parent.width - 150px; y: 28px; text: "Close"; clicked => { root.in-settings = false; keys.focus(); } }
        for name[i] in root.tabs: Rectangle {
            x: 48px; y: 100px + i * 52px; width: 200px; height: 44px; border-radius: 8px;
            background: i == root.tab ? #ffffff1f : transparent;
            Text { text: name; color: i == root.tab ? accent : #c5cbda; font-size: 18px; }
            TouchArea { clicked => { root.pick-tab(i); keys.focus(); } }
        }
        for r[i] in root.rows: Rectangle {
            x: 290px; y: 100px + i * 52px; width: root.width - 340px; height: 44px; border-radius: 8px;
            background: i == root.cursor ? #ffffff14 : transparent;
            border-width: i == root.cursor ? 2px : 0px; border-color: accent;
            Text { x: 16px; text: r.label; color: white; font-size: 18px; height: 100%; vertical-alignment: center; }
            Text { x: parent.width - self.width - 16px; text: "‹  " + r.value + "  ›"; color: accent;
                font-size: 18px; height: 100%; vertical-alignment: center; }
            TouchArea { clicked => { root.change(i, 1); keys.focus(); } }
        }
    }
}
}
