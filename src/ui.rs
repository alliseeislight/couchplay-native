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
    Rectangle { background: @linear-gradient(180deg, #05070dcc 0%, #05070d33 40%, #05070df2 100%); opacity: dim; }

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
        Text { x: 48px; y: 28px; text: "CouchPlay"; font-size: 24px; color: white; }
        Button { x: parent.width - 380px; y: 24px; text: "Settings"; clicked => { root.open-settings(); keys.focus(); } }
        Text { x: parent.width - 270px; y: 32px; text: date; font-size: 16px; color: #c5cbda; }
        Text { x: parent.width - 110px; y: 28px; text: clock; font-size: 22px; color: white; }

        for t[i] in root.tiles: Rectangle {
            property <bool> on: i == root.selected;
            x: 48px + i * (card + 16px) + (i > root.selected ? big - card : 0px);
            y: shelf-y + (on ? 0px : (big - card) * 0.75);
            width: on ? big : card;
            height: self.width * 1.5;
            background: #1a2030;
            border-radius: corner;
            border-width: on ? 3px : 0px;
            border-color: accent;
            drop-shadow-blur: on ? 30px : 0px;
            drop-shadow-color: accent.with-alpha(0.6);
            clip: true;
            animate x, y, width { duration: speed; easing: ease-out; }
            if t.has-cover: Image { width: 100%; height: 100%; source: t.cover; image-fit: cover; }
            if !t.has-cover: Text { width: parent.width - 16px; height: 100%; x: 8px; text: t.title;
                color: white; wrap: word-wrap; horizontal-alignment: center; vertical-alignment: center; }
        }

        if show-title: Text { x: 48px; y: title-y; width: parent.width - 96px; text: heading;
            font-size: 44px; color: white; overflow: elide; }
        if show-title: Text { x: 48px; y: title-y + 68px; text: detail; font-size: 18px; color: #c5cbda; }
        if show-hints: Text { x: 48px; y: parent.height - 40px; color: #c5cbda;
            text: "Enter / A: Play      Arrows / D-pad: Browse      S / Start: Settings"; }
        Text { x: parent.width - 400px; y: parent.height - 40px; text: status; color: #ffd479; }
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
