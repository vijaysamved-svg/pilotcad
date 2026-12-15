<p align="center"><img src="assets/app-icon/hicolor/256x256/apps/com.deskpilot.pilotcad.png" alt="PilotCAD" width="128"></p>

<h1 align="center">PilotCAD</h1>
<p align="center"><b>2D CAD drafting: drawing and editing tools, layers, dimensions and DXF/DWG.</b><br>Part of <b>DeskPilot Studio</b>, the one dashboard for every creative and office tool.</p>

<p align="center"><img src="docs/deskpilot/screenshot.png" alt="PilotCAD running on Windows" width="900"></p>

*PilotCAD built from this repository and running on Windows (our own screenshot).*

## What it is

PilotCAD is one of the engines of **DeskPilot Studio**. In the Studio it backs the **3D (2D CAD)** editor: the Studio's
own editor handles quick jobs, and PilotCAD opens for the full professional tool set. AI agent teams drive it
through its command line and MCP server (`pilotcad-cli mcp`), so every menu command is also an agent tool.

## How it is different from the original

- **Our name, icon and look.** No upstream names or logos (their brand licence requires this for modified versions).
- **Works offline.** No community, website, feedback or "more apps" links, no online update check, no online
  plugin or model downloads. It never contacts the original authors' services.
- **Updated with DeskPilot Studio**, not from an online release feed.
- **Tested on every change**: the upstream test suite runs on Windows for each commit, updated where we changed behaviour.

## Build

Every push to `main` builds `pilotcad.exe` (and its CLI) for Windows and runs the tests: see
`.github/workflows/build-windows.yml`. The download is the `pilotcad-windows-x64` artifact of the run.

```
cargo build --release -p pilotcad
```

## Credits and licence

PilotCAD is a modified version of [CADCraft](https://github.com/storytold/cadcraft) by the ArtCraft team and its
contributors, used under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`). Their copyright and the
third-party notices are kept in `NOTICE` and `ATTRIBUTION.md`. Nothing here is made, sponsored or endorsed by the
ArtCraft Team. The upstream project notes, rebranded, are in [`docs/upstream-readme.md`](docs/upstream-readme.md).
