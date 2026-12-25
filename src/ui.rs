slint::slint! {
import { LineEdit, Button } from "std-widgets.slint";

export struct Tile { title: string, cover: image, has-cover: bool }

export struct Row { label: string, value: string }

export struct Setting { label: string, value: string, kind: int, frac: float }

component PadDiagram inherits Rectangle {
 property <float> s: min(self.width / 500px, self.height / 360px);
 Rectangle { width: 500px * parent.s; height: 360px * parent.s;
  Image { width: 100%; height: 100%; source: @image-url("../assets/controller.svg"); }
  Text { x: 4.0px * root.s; y: 18px * root.s; width: 104.0px * root.s; text: "L2"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 31px * root.s; width: 104.0px * root.s; text: "Previous category"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 54px * root.s; width: 104.0px * root.s; text: "L1"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 67px * root.s; width: 104.0px * root.s; text: "Previous tab / shrink"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 90px * root.s; width: 104.0px * root.s; text: "Create"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 103px * root.s; width: 104.0px * root.s; text: "Edit game art"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 126px * root.s; width: 104.0px * root.s; text: "D-pad"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 139px * root.s; width: 104.0px * root.s; text: "Browse and navigate"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 180px * root.s; width: 104.0px * root.s; text: "Left stick"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 193px * root.s; width: 104.0px * root.s; text: "Browse and navigate"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 228px * root.s; width: 104.0px * root.s; text: "L3"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 241px * root.s; width: 104.0px * root.s; text: "Not used"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 288px * root.s; width: 104.0px * root.s; text: "PS button"; font-size: 10px * root.s; color: white; horizontal-alignment: right; }
  Text { x: 4.0px * root.s; y: 301px * root.s; width: 104.0px * root.s; text: "Not used"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: right; }
  Text { x: 392.0px * root.s; y: 18px * root.s; width: 104.0px * root.s; text: "R2"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 31px * root.s; width: 104.0px * root.s; text: "Next category"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 54px * root.s; width: 104.0px * root.s; text: "R1"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 67px * root.s; width: 104.0px * root.s; text: "Next tab / enlarge"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 84px * root.s; width: 104.0px * root.s; text: "Options"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 97px * root.s; width: 104.0px * root.s; text: "Settings"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 114px * root.s; width: 104.0px * root.s; text: "Triangle"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 127px * root.s; width: 104.0px * root.s; text: "Friends"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 144px * root.s; width: 104.0px * root.s; text: "Circle"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 157px * root.s; width: 104.0px * root.s; text: "Back"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 174px * root.s; width: 104.0px * root.s; text: "Cross"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 187px * root.s; width: 104.0px * root.s; text: "Play / select"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 204px * root.s; width: 104.0px * root.s; text: "Square"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 217px * root.s; width: 104.0px * root.s; text: "Achievements"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 244px * root.s; width: 104.0px * root.s; text: "Right stick"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 257px * root.s; width: 104.0px * root.s; text: "Not used"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 280px * root.s; width: 104.0px * root.s; text: "R3"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 293px * root.s; width: 104.0px * root.s; text: "Not used"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 316px * root.s; width: 104.0px * root.s; text: "Touchpad"; font-size: 10px * root.s; color: white; horizontal-alignment: left; }
  Text { x: 392.0px * root.s; y: 329px * root.s; width: 104.0px * root.s; text: "Not used"; font-size: 8px * root.s; color: #9fb0d0; horizontal-alignment: left; }
 }
}
component KeyDiagram inherits Rectangle {
 property <float> s: min(self.width / 500px, self.height / 360px);
 Rectangle { width: 500px * parent.s; height: 360px * parent.s;
  Image { width: 100%; height: 100%; source: @image-url("../assets/keyboard.svg"); }
  Text { x: 9.0px * root.s; y: 61px * root.s; width: 43.8px * root.s; text: "Esc"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 80px * root.s; width: 43.8px * root.s; text: "Back"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 52.8px * root.s; y: 61px * root.s; width: 43.8px * root.s; text: "F11"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 52.8px * root.s; y: 80px * root.s; width: 43.8px * root.s; text: "Screen"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "1"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 50.9px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "2"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 92.8px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "3"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 134.7px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "4"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 176.7px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "5"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 218.6px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "6"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 260.5px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "7"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 302.4px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "8"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 344.3px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "-"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 344.3px * root.s; y: 121px * root.s; width: 41.9px * root.s; text: "Shrink"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 386.2px * root.s; y: 102px * root.s; width: 41.9px * root.s; text: "+"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 386.2px * root.s; y: 121px * root.s; width: 41.9px * root.s; text: "Grow"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 428.1px * root.s; y: 102px * root.s; width: 62.9px * root.s; text: "⌫"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 143px * root.s; width: 54.5px * root.s; text: "Tab"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 162px * root.s; width: 54.5px * root.s; text: "Next"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 63.5px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "Q"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 63.5px * root.s; y: 162px * root.s; width: 41.9px * root.s; text: "Tab −"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 105.4px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "W"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 147.3px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "E"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 147.3px * root.s; y: 162px * root.s; width: 41.9px * root.s; text: "Tab +"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 189.2px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "R"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 231.1px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "T"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 231.1px * root.s; y: 162px * root.s; width: 41.9px * root.s; text: "Trophy"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 273.1px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "Y"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 315.0px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "U"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 356.9px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "["; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 356.9px * root.s; y: 162px * root.s; width: 41.9px * root.s; text: "Cat −"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 398.8px * root.s; y: 143px * root.s; width: 41.9px * root.s; text: "]"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 398.8px * root.s; y: 162px * root.s; width: 41.9px * root.s; text: "Cat +"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 184px * root.s; width: 67.1px * root.s; text: "Caps"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 76.1px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "A"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 118.0px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "S"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 118.0px * root.s; y: 203px * root.s; width: 41.9px * root.s; text: "Settings"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 159.9px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "D"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 201.8px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "F"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 201.8px * root.s; y: 203px * root.s; width: 41.9px * root.s; text: "Friends"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 243.7px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "G"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 285.6px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "H"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 327.5px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "J"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 369.5px * root.s; y: 184px * root.s; width: 41.9px * root.s; text: "L"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 369.5px * root.s; y: 203px * root.s; width: 41.9px * root.s; text: "Logo"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 411.4px * root.s; y: 184px * root.s; width: 79.6px * root.s; text: "Enter"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 411.4px * root.s; y: 203px * root.s; width: 79.6px * root.s; text: "Play"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 225px * root.s; width: 83.8px * root.s; text: "Shift"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 92.8px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "Z"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 134.7px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "X"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 176.7px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "C"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 176.7px * root.s; y: 244px * root.s; width: 41.9px * root.s; text: "Art"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 218.6px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "V"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 260.5px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "B"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 302.4px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "N"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 344.3px * root.s; y: 225px * root.s; width: 41.9px * root.s; text: "↑"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 344.3px * root.s; y: 244px * root.s; width: 41.9px * root.s; text: "Up"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 9.0px * root.s; y: 266px * root.s; width: 68.9px * root.s; text: "Ctrl"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 77.9px * root.s; y: 266px * root.s; width: 68.9px * root.s; text: "Alt"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 353.3px * root.s; y: 266px * root.s; width: 45.9px * root.s; text: "←"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 353.3px * root.s; y: 285px * root.s; width: 45.9px * root.s; text: "Left"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 399.2px * root.s; y: 266px * root.s; width: 45.9px * root.s; text: "↓"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 399.2px * root.s; y: 285px * root.s; width: 45.9px * root.s; text: "Down"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
  Text { x: 445.1px * root.s; y: 266px * root.s; width: 45.9px * root.s; text: "→"; font-size: 10px * root.s; color: white; horizontal-alignment: center; }
  Text { x: 445.1px * root.s; y: 285px * root.s; width: 45.9px * root.s; text: "Right"; font-size: 7.5px * root.s; color: #e4ecff; horizontal-alignment: center; }
 }
}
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
    in-out property <int> editor;
    in property <string> ed-title;
    in property <string> ed-info;
    in property <string> ed-status;
    in-out property <string> query;
    in property <[string]> results;
    in property <[Tile]> thumbs;
    in-out property <int> ed-cursor;
    in property <image> crop-image;
    in property <float> crop-w: 1;
    in property <float> crop-h: 1;
    in-out property <float> crop-x;
    in-out property <float> crop-y;
    in-out property <float> zoom: 1;
    out property <int> columns: max(1, floor((self.width - 96px) / 190px));
    in-out property <int> ed-tab;
    in property <float> crop-aspect: 1;
    in property <bool> custom-logo;
    in property <image> logo-image;
    in property <float> logo-ratio: 0.5;
    in-out property <bool> has-logo;
    in-out property <bool> picking-logo;
    in-out property <float> logo-x;
    in-out property <float> logo-y;
    in-out property <float> logo-w;
    in property <[Tile]> logo-choices;
    callback ed-add-logo();
    callback ed-upload(bool);
    callback ed-pick-logo(int);
    callback ed-remove-logo();
    callback ed-logo-size(float);
    callback ed-pick-tab(int);
    callback ed-saved();
    callback edit-cover();
    callback ed-search();
    callback ed-choose(int);
    callback ed-own();
    callback ed-reset();
    callback ed-save();
    callback ed-back();
    callback ed-step(int, int);
    callback ed-confirm();
    callback ed-zoom(float);
    in-out property <string> steam-state: "Not signed in";
    in property <[Tile]> tiles;
    in property <int> selected;
    in property <string> heading;
    in-out property <string> category: "All games";
    callback select-category(string);
    callback cycle-category(int);
    in property <[string]> categories: ["All games"];
    in property <int> cat-index;
    in property <image> custom-wall;
    in property <bool> has-wall;
    in-out property <bool> editing-home;
    in-out property <int> edit-target;
    in-out property <float> clock-x: -1;
    in-out property <float> clock-y: -1;
    in-out property <float> date-x: -1;
    in-out property <float> date-y: -1;
    callback home-save();
    callback home-cancel();
    callback home-reset();
    callback home-nudge(int, int);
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
    if has-wall: Image { width: 100%; height: 100%; source: custom-wall; image-fit: cover; }
    Rectangle { background: @linear-gradient(180deg, #05070d99 0%, #05070d00 30%, #05070d22 65%, #05070df0 100%); opacity: dim; }

    keys := FocusScope {
        key-pressed(e) => {
            if (signing-in) { return reject; }
            if (e.text == Key.F11) { root.toggle-full(); }
            else if (editing-home) {
                if (e.text == Key.LeftArrow) { root.home-nudge(-1, 0); }
                else if (e.text == Key.RightArrow) { root.home-nudge(1, 0); }
                else if (e.text == Key.UpArrow) { root.home-nudge(0, -1); }
                else if (e.text == Key.DownArrow) { root.home-nudge(0, 1); }
                else if (e.text == Key.Tab) { root.edit-target = 1 - root.edit-target; }
                else if (e.text == Key.Return) { root.home-save(); }
                else if (e.text == Key.Escape) { root.home-cancel(); }
                else { return reject; }
            }
            else if (editor > 0) {
                if (e.text == Key.LeftArrow) { root.ed-step(-1, 0); }
                else if (e.text == Key.RightArrow) { root.ed-step(1, 0); }
                else if (e.text == Key.UpArrow) { root.ed-step(0, -1); }
                else if (e.text == Key.DownArrow) { root.ed-step(0, 1); }
                else if (e.text == Key.Return) { root.ed-confirm(); }
                else if (e.text == Key.Escape) { root.ed-back(); }
                else if (e.text == "q") { root.ed-pick-tab(root.ed-tab - 1); }
                else if (e.text == "e") { root.ed-pick-tab(root.ed-tab + 1); }
                else if (e.text == "+" || e.text == "=") { root.ed-logo-size(0.1); }
                else if (e.text == "-") { root.ed-logo-size(-0.1); }
                else if (e.text == "l") { root.ed-add-logo(); }
                else { return reject; }
            }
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
            else if (e.text == "c") { root.edit-cover(); }
            else if (e.text == "f") { root.open-panel(1); }
            else if (e.text == "t") { root.open-panel(2); }
            else if (e.text == "[") { root.cycle-category(-1); }
            else if (e.text == "]") { root.cycle-category(1); }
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
            for n[i] in ["Games"]: Rectangle {
                width: 100px; border-radius: 18px; background: i == 1 ? #ffffff26 : transparent;
                Text { text: n; color: white; font-size: 17px; }
                TouchArea { clicked => {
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
        }
        Flickable { x: 120px; y: 70px; width: parent.width - 140px; height: 30px; interactive: false;
            for c[i] in root.categories: Rectangle {
                x: (i - max(0, root.cat-index - 4)) * 118px; width: 110px; height: 28px; border-radius: 14px;
                background: i == root.cat-index ? #ffffff33 : #00000055;
                Text { width: 100%; height: 100%; text: c; color: white; font-size: 12px; overflow: elide;
                    horizontal-alignment: center; vertical-alignment: center; }
                TouchArea { clicked => { root.select-category(c); keys.focus(); } }
            }
        }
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
        if !ps5 && custom-logo: Image { x: left; y: sy - 170px * k; width: 360px * k; height: 150px * k;
            source: game-logo; image-fit: contain; }
        if ps5 && show-title: Text { x: left + bw + 16px * k; y: sy + bw * ratio - self.height - 4px;
            text: heading; color: white; font-size: title-size * k; font-weight: 300; }
        if ps5: Image { x: left; y: parent.height - 330px * k; width: 340px * k; height: 150px * k;
            source: game-logo; image-fit: contain; }
        if ps5: Rectangle { x: left; y: parent.height - 150px * k; width: 210px * k; height: 48px * k;
            border-radius: self.height / 2; background: play.has-hover ? accent : white;
            Text { text: "Play"; color: #10141f; font-size: 19px * k; font-weight: 600; }
            play := TouchArea { clicked => { root.launch(); keys.focus(); } }
        }
        if show-hints: HorizontalLayout { x: parent.width - self.preferred-width - 32px; y: parent.height - 38px; height: 24px; spacing: 28px;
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
            if root.tab == 3: Rectangle {
                x: 300px; y: 180px; width: root.width - 320px; height: root.height - 196px;
                PadDiagram { x: 0; width: parent.width / 2 - 10px; height: 100%; }
                Rectangle { x: parent.width / 2; width: 1px; height: 100%; background: #ffffff33; }
                KeyDiagram { x: parent.width / 2 + 10px; width: parent.width / 2 - 10px; height: 100%; }
            }
            for r[i] in root.rows: Rectangle {
                x: 320px; y: 116px + (i - max(0, root.cursor - 7)) * min(60px, (root.height - 150px) / 8);
                visible: i >= root.cursor - 7 && self.y < root.height - 40px;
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
                if r.label == "Upload app logo": Image { x: parent.width - 110px; y: 6px; width: 56px;
                    height: parent.height - 12px; source: logo; image-fit: contain; }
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
    if editor > 0 && !signing-in: Rectangle {
        background: #070b16fa;
        TouchArea { }
        Text { x: 48px; y: 28px; text: ed-title; font-size: 28px; color: white; }
        Text { x: 48px; y: 68px; text: ed-info; font-size: 14px; color: #aeb6c8; }
        HorizontalLayout { x: parent.width - self.preferred-width - 32px; y: 30px; height: 34px; width: self.preferred-width; spacing: 8px;
            Button { text: "Upload file"; clicked => { root.ed-upload(false); keys.focus(); } }
            if ed-tab != 3: Button { text: "Use current art"; clicked => { root.ed-own(); keys.focus(); } }
            Button { text: "Automatic"; clicked => { root.ed-reset(); keys.focus(); } }
            Button { text: "Back"; clicked => { root.ed-back(); keys.focus(); } }
        }
        HorizontalLayout { x: 48px; y: 96px; height: 36px; width: self.preferred-width; spacing: 10px;
            for n[i] in ["Home card", "Background", "Poster", "Logo"]: Rectangle {
                width: 130px; border-radius: 18px; background: i == ed-tab ? #ffffff2e : #ffffff0a;
                Text { text: n; color: i == ed-tab ? white : #98a2ba; font-size: 15px; }
                TouchArea { clicked => { root.ed-pick-tab(i); keys.focus(); } }
            }
        }
        HorizontalLayout { x: 48px; y: 144px; width: min(620px, parent.width - 96px); height: 36px; spacing: 8px;
            LineEdit { text <=> root.query; placeholder-text: "Game name"; accepted => { root.ed-search(); keys.focus(); } }
            Button { text: "Search"; clicked => { root.ed-search(); keys.focus(); } }
        }
        Text { x: 48px; y: 190px; text: ed-status; color: #ffd479; }
        if editor == 1: Rectangle {
            x: 48px; y: 220px; width: min(620px, parent.width - 96px); height: parent.height - 230px;
            for name[i] in root.results: Rectangle {
                x: 0; y: i * 48px; width: parent.width; height: 44px; border-radius: 8px;
                background: #ffffff0d; border-width: i == root.ed-cursor ? 2px : 0px; border-color: white;
                Text { x: 16px; width: parent.width - 32px; height: 100%; vertical-alignment: center; overflow: elide;
                    text: name; color: white; font-size: 17px; }
                TouchArea { clicked => { root.ed-choose(i); keys.focus(); } }
            }
        }
        if editor == 2: Flickable {
            x: 48px; y: 220px; width: parent.width - 96px; height: parent.height - 230px;
            viewport-height: ceil(root.thumbs.length / root.columns) * 212px;
            property <int> at: root.ed-cursor;
            changed at => { self.viewport-y = -max(0px, min(self.viewport-height - self.height,
                (floor(root.ed-cursor / root.columns) - 1) * 212px)); }
            for t[i] in root.thumbs: Rectangle {
                x: mod(i, root.columns) * 190px; y: floor(i / root.columns) * 212px;
                width: 180px; height: 204px;
                Rectangle { y: 0; width: 180px; height: 180px; background: #ffffff0d; border-radius: 8px;
                    border-width: i == root.ed-cursor ? 3px : 0px; border-color: accent;
                    Image { width: 174px; height: 174px; source: t.cover; image-fit: contain; }
                }
                Text { y: 184px; text: t.title; color: #aeb6c8; font-size: 12px; }
                TouchArea { clicked => { root.ed-choose(i); keys.focus(); } }
            }
        }
        if editor == 3: Rectangle {
            property <length> bh: min(460px, parent.height - 330px);
            property <length> box: min(self.bh * crop-aspect, parent.width - 96px);
            property <length> boxh: self.box / crop-aspect;
            property <float> scale: max((self.box / 1px) / crop-w, (self.boxh / 1px) / crop-h) * zoom;
            property <length> iw: crop-w * scale * 1px;
            property <length> ih: crop-h * scale * 1px;
            x: (parent.width - self.width) / 2; y: 220px; width: self.box; height: self.boxh + 60px;
            Rectangle { y: 0; width: parent.box; height: parent.boxh; clip: true; border-width: 3px; border-color: white;
                Image { width: iw; height: ih; x: -(iw - parent.width) * crop-x; y: -(ih - parent.height) * crop-y;
                    source: crop-image; }
                TouchArea {
                    property <float> from-x;
                    property <float> from-y;
                    changed pressed => { if (self.pressed) { self.from-x = crop-x; self.from-y = crop-y; } }
                    moved => {
                        if (iw > self.width + 1px) { crop-x = max(0, min(1, self.from-x - (self.mouse-x - self.pressed-x) / (iw - self.width))); }
                        if (ih > self.height + 1px) { crop-y = max(0, min(1, self.from-y - (self.mouse-y - self.pressed-y) / (ih - self.height))); }
                    }
                }
                if has-logo: Image {
                    width: parent.width * logo-w; height: self.width * logo-ratio;
                    x: parent.width * logo-x - self.width / 2; y: parent.height * logo-y - self.height / 2;
                    source: logo-image;
                    TouchArea {
                        moved => {
                            logo-x = max(0, min(1, logo-x + (self.mouse-x - self.pressed-x) / box));
                            logo-y = max(0, min(1, logo-y + (self.mouse-y - self.pressed-y) / boxh));
                        }
                    }
                }
            }
            HorizontalLayout { y: parent.boxh + 16px; height: 36px; spacing: 8px; alignment: center;
                Button { text: "Zoom −"; clicked => { root.ed-zoom(-0.1); keys.focus(); } }
                Button { text: "Zoom +"; clicked => { root.ed-zoom(0.1); keys.focus(); } }
                Button { text: has-logo ? "Change logo" : "Add logo"; clicked => { root.ed-add-logo(); keys.focus(); } }
                if has-logo: Button { text: "Logo −"; clicked => { root.ed-logo-size(-0.1); keys.focus(); } }
                if has-logo: Button { text: "Logo +"; clicked => { root.ed-logo-size(0.1); keys.focus(); } }
                if has-logo: Button { text: "Remove logo"; clicked => { root.ed-remove-logo(); keys.focus(); } }
                Button { text: "Save"; clicked => { root.ed-save(); keys.focus(); } }
            }
        }
    }

    if editor == 3 && picking-logo: Rectangle {
        x: 48px; y: 220px; width: parent.width - 96px; height: parent.height - 240px;
        background: #0c1222; border-radius: 12px;
        TouchArea { }
        Button { x: 12px; y: 10px; text: "Upload a logo"; clicked => { root.ed-upload(true); keys.focus(); } }
        Button { x: parent.width - 100px; y: 10px; text: "Cancel"; clicked => { root.picking-logo = false; keys.focus(); } }
        Flickable {
            x: 12px; y: 56px; width: parent.width - 24px; height: parent.height - 68px;
            property <int> cols: max(1, floor(self.width / 212px));
            viewport-height: ceil(root.logo-choices.length / self.cols) * 122px;
            for t[i] in root.logo-choices: Rectangle {
                x: mod(i, parent.cols) * 212px; y: floor(i / parent.cols) * 122px;
                width: 200px; height: 110px; border-radius: 8px; background: #ffffff1f;
                Image { width: 184px; height: 94px; source: t.cover; image-fit: contain; }
                TouchArea { clicked => { root.ed-pick-logo(i); keys.focus(); } }
            }
        }
    }

    if editor == 0: Rectangle { width: 0; height: 0; }
    if (!signing-in && !in-settings) || preview || editing-home: Rectangle {
        width: clock-text.preferred-width + 8px; height: clock-text.preferred-height;
        x: clock-x < 0 ? 6px : clock-x * (root.width - self.width);
        y: clock-y < 0 ? root.height - self.height - 22px : clock-y * (root.height - self.height);
        border-width: editing-home ? 1px : 0px; border-color: edit-target == 0 ? accent : #ffffff55;
        clock-text := Text { text: clock; color: white; font-size: 22px; }
        if editing-home: TouchArea {
            pointer-event(e) => { edit-target = 0; }
            moved => {
                clock-x = max(0, min(1, (parent.x + self.mouse-x - self.pressed-x) / (root.width - parent.width)));
                clock-y = max(0, min(1, (parent.y + self.mouse-y - self.pressed-y) / (root.height - parent.height)));
            }
        }
    }
    if (!signing-in && !in-settings) || preview || editing-home: Rectangle {
        width: date-text.preferred-width + 8px; height: date-text.preferred-height;
        x: date-x < 0 ? 6px : date-x * (root.width - self.width);
        y: date-y < 0 ? root.height - self.height - 3px : date-y * (root.height - self.height);
        border-width: editing-home ? 1px : 0px; border-color: edit-target == 1 ? accent : #ffffff55;
        date-text := Text { text: date; color: white; font-size: 13px; }
        if editing-home: TouchArea {
            pointer-event(e) => { edit-target = 1; }
            moved => {
                date-x = max(0, min(1, (parent.x + self.mouse-x - self.pressed-x) / (root.width - parent.width)));
                date-y = max(0, min(1, (parent.y + self.mouse-y - self.pressed-y) / (root.height - parent.height)));
            }
        }
    }
    if editing-home: HorizontalLayout { x: (root.width - self.preferred-width) / 2; y: 110px; height: 36px;
        width: self.preferred-width; spacing: 10px;
        Text { text: "Drag the clock or date"; color: white; vertical-alignment: center; }
        Button { text: "Save"; clicked => { root.home-save(); keys.focus(); } }
        Button { text: "Default"; clicked => { root.home-reset(); keys.focus(); } }
        Button { text: "Cancel"; clicked => { root.home-cancel(); keys.focus(); } }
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
