# App icons

The stable icon is `pilotcad-1024.png` (the padded master). The packaging scripts derive the other
sizes from it:

| File | Where it goes |
|---|---|
| `pilotcad.ico` | `pilotcad.exe` resources and the MSI shortcuts (Windows) |
| `pilotcad.icns` | `PilotCAD.app/Contents/Resources` (macOS) |
| `pilotcad-256.png` | the window and About icon on Linux, and the AppImage/menu entry |
| `hicolor/<size>/apps/com.deskpilot.pilotcad.png` | the freedesktop icon theme, so docks and menus find the app by its id |

## Nightly

The Nightly channel has its own icon, so a nightly window, taskbar button and bundle are not
mistaken for the stable app. It is the same mark — foreground unchanged, no badge — on a deeper
background, derived from the stable 1024 master (never an upscale):

| File | Where it goes |
|---|---|
| `pilotcad-nightly-1024.png` | the master the `.icns` is generated from |
| `pilotcad-nightly.png` | the Linux nightly tar (`pilotcad-nightly.png` beside the executable) |
| `pilotcad-nightly.ico` | `pilotcad.exe` of a nightly build (`build.rs`) |
| `pilotcad-nightly.icns` | `PilotCAD Nightly.app/Contents/Resources`, `CFBundleIconFile pilotcad-nightly` |

`nightly-provenance.json` records the exact transform (which pixels changed, and from which
colour), so the nightly icon can be regenerated or reviewed against the stable one. Regenerating
either set is a deliberate change: check the result at 16 px before replacing a file.
