# Boo app: visual assets for Duet

The shell now ships as **Boo** (product name, window title, menus). Its icons are still the Kairmel mark. Duet delivers
the Boo set below; drop each file at the path shown and run `npx tauri icon <source.png>` once the 1024 px master exists
(it regenerates the desktop and Android sizes from one source).

Brand: Boo main reference (cone hat, burgundy vest) and the umbrella palette already in `brand.css`
(Kairmel crimson #a61e3d, Boo burgundy #7a2232, Boo sand #e6d3b8, ink #1a1514). Public copy: Boo + add-on names only.

| Asset | Size / format | Path |
|---|---|---|
| Master app icon | 1024x1024 PNG, transparent, works at 16 px | `src-tauri/icons/source/boo.png` (+ `boo.svg` if vector) |
| Desktop icons (generated) | 32, 64, 128, 256 (128@2x) PNG, `.ico`, `.icns` | `src-tauri/icons/` (names already in `tauri.conf.json`) |
| Android launcher (generated) | mipmap-mdpi..xxxhdpi, adaptive foreground + background | `src-tauri/gen/android/app/src/main/res/mipmap-*` |
| Android splash / background colour | colour + centred mark | `src-tauri/gen/android/app/src/main/res/values*/` |
| Launcher tiles, one per add-on: Boo, Build, Team, Front Desk agents, Box (Guard later) | 96x96 SVG or PNG @2x, same style | `src/assets/addons/<name>.svg` (new folder; launcher wiring is a follow-up) |
| Offline / launcher page header | Boo wordmark, SVG | `src/assets/boo-wordmark.svg` |
| Store screenshots (later, for any store listing) | 1280x800 desktop, 1080x1920 phone | not in repo |

Same icons as the Boo PWA (`growthlooplab.com/icon-192.png`, `icon-512.png`) so web and installed app match.
