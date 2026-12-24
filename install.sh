#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
cargo build --release
install -Dm755 target/release/couchplay "$HOME/.local/bin/couchplay-native"
install -Dm644 assets/icon.svg "$HOME/.local/share/icons/hicolor/scalable/apps/couchplay-native.svg"
mkdir -p "$HOME/.local/share/applications"
cat > "$HOME/.local/share/applications/couchplay-native.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=CouchPlay
Comment=Console-style game launcher
Exec=$HOME/.local/bin/couchplay-native --fullscreen
Icon=$HOME/.local/share/icons/hicolor/scalable/apps/couchplay-native.svg
Terminal=false
Categories=Game;
DESKTOP
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "Installed. Search for CouchPlay in your launcher."
