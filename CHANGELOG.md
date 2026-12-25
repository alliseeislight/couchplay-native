# CouchPlay v19

## Changed
- Clock and date sit in the bottom-left corner; drag them via Customization > Edit home screen.
- Wallpapers: images, GIFs and videos (needs ffmpeg). Add, choose, preview, remove.
- Categories from Steam store genres and your Steam collections. L2/R2 or [ ] to switch.
- Controller & keyboard: illustrated diagrams. The controller is an original generic drawing
  with PlayStation symbols, not a copy of the DualSense.
- Left stick now navigates. App logo is copied into CouchPlay's folder and can be restored.
- Always starts fullscreen (run with --windowed to override).

## Install
    sudo pacman -S --needed ffmpeg xdg-desktop-portal-gtk
    bash install.sh

## Still incomplete
- No in-app Store (the Store button stays removed).
- Genres load in the background; games not on Steam by exact name get none.
  "Platformer" is only detected from the store description.
- Video wallpapers are silent, 720p, and keep playing while a game runs.
- Not tested on Hyprland, with a physical controller, or with a real Steam library.
