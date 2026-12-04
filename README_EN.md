<div align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="QuotaMate icon" />
  <h1>QuotaMate</h1>
  <p><strong>Keep Codex and Antigravity quota in your menu bar, system tray, or desktop pet</strong></p>
  <p><a href="README.md">简体中文</a> · <a href="README_EN.md">English</a></p>
  <p>
    <img alt="Windows 10 / 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows" />
    <img alt="macOS 10.15+" src="https://img.shields.io/badge/macOS-10.15%2B-000000?logo=apple" />
    <img alt="Ubuntu 22.04 / 24.04" src="https://img.shields.io/badge/Ubuntu-22.04%20%7C%2024.04-E95420?logo=ubuntu" />
    <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri" />
    <img alt="Local first" src="https://img.shields.io/badge/Data-Local%20first-24B47E" />
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-F4C542.svg" /></a>
  </p>
  <p><a href="https://github.com/yueyisui/QuotaMate/releases/latest"><strong>Download the latest release</strong></a> · <a href="#first-run">First run</a> · <a href="#build-from-source">Build from source</a></p>
</div>

QuotaMate is a lightweight local quota companion. It reads the **5-hour quota, weekly quota, reset times, and reset credits** returned by the local Codex CLI, and the **model quotas and reset times** from a running Antigravity instance, then keeps them visible through a compact display or a desktop pet.

It reuses your existing local Codex and Antigravity sign-ins. There is no token to paste, no web scraping, and no QuotaMate-hosted service receiving your usage data.

> [!IMPORTANT]
> QuotaMate is an independent community project, not an official OpenAI product. Releases support Windows x64, Apple Silicon Macs, and Ubuntu x64.

## At a glance

| Capability | What it does |
| --- | --- |
| Live quota | Shows the account's reported quota windows, countdowns, and exact reset times; adapts when no 5-hour window is reported |
| Two glanceable modes | Native macOS menu bar / Ubuntu top bar / Windows compact widget, or a cross-platform desktop pet |
| Custom pets | Imports transparent PNG, WebP, or animated GIF files and keeps a local history |
| Two quota sources | Codex and Antigravity refresh independently; an unavailable source does not block the other |
| Local first | Talks directly to the local Codex App Server and Antigravity language server |
| Scheduler | Runs one minimal, read-only Codex session at selected local times |
| Desktop-friendly | Bilingual UI, multi-monitor support, position memory, opacity, and autostart |

## Antigravity quota

- Open Antigravity on the same computer and sign in. QuotaMate discovers its local language server automatically.
- The dashboard shows Codex and Gemini 5-hour/weekly quotas and reset times. Account, plan and other model data are kept in expandable Details.
- Compact mode uses short `C`/`G` labels with the reported `5h`/`W` percentages; Ubuntu places both sources on one panel line. Weekly-only accounts omit `5h`; plan prices never determine available windows.
- Settings let you disable Antigravity monitoring, hide Gemini in compact mode, or make pet energy follow Antigravity · Gemini. Pet energy follows Codex by default.
- Queries only read quota status and do not send model prompts. Not running, connection failures, and unknown percentages remain distinct; disabling monitoring clears old data.
- Antigravity's local interface is internal and may change with updates. Missing percentages and quota periods are never invented as 0%, 100%, or a fixed weekly allowance.

These are Antigravity model quotas, separate from Gemini web chat and Gemini API usage.

## Compact mode

Compact mode keeps only the numbers that matter. Show `5h`, `W`, or both. It is mutually exclusive with pet mode, so quota is never duplicated across the desktop.

<p align="center">
  <img src="docs/images/status-bar-overview.png" width="100%" alt="QuotaMate keeps Codex quota visible in the macOS menu bar and a compact Windows desktop widget" />
</p>

### macOS: native menu bar quota

- Choose Codex or Gemini independently in Settings → Menu bar → Quota sources. The QuotaMate icon remains available when both are turned off.
- Under Appearance, choose **Two rows** or **Three-row grid**, then show or hide the logo, `C/G`, and `5h/W` labels. A missing cell in a shared period shows `—`.
- The quota window selection applies to Codex and Gemini. Each source falls back to its reported windows when the selected period is absent.
- Left-click to open a detailed quota panel underneath; it closes when focus moves away or the pointer leaves.
- Right-click to switch display modes or select Codex and Gemini under Menu bar sources.
- Clicking the Dock icon restores the main window after it has been closed or minimized.

### Ubuntu: native top-bar quota

- Shows an app icon and **`C 5h 50% · W 63% | G 5h 80% · W 90%`** in the panel by default, without a compact desktop window.
- Select Codex and Gemini independently under **Top bar sources** in the indicator menu. Choices stay in sync with Settings and survive restarts; turning off both leaves the icon available. The Gemini item is disabled while Antigravity monitoring is off.
- The selected quota periods apply to both providers, falling back to reported periods when needed. Unknown or unavailable Gemini quota shows `—`.
- Click the indicator for a native menu with live usage, refresh, scheduler, settings, display modes, and Exit. Click the quota row to open full details.
- GNOME requires AppIndicator support. Some desktops display only the icon; the menu still shows live quota.
- See [Ubuntu first run](docs/ubuntu-first-run.md) for installation and extension setup.

### Windows: floating compact widget

- Uses a borderless widget whose width adapts to the selected quota windows.
- Click for details and move the pointer away to collapse; drag it, lock its position, or keep it on top.
- Right-click to open the main window, switch to pet mode, or hide the widget.

## Desktop pet

The pet uses the 5-hour quota for its energy state, falling back to weekly or another reported window. If none are reported, it shows “Awaiting data” instead of implying exhausted or unlimited quota.

<p align="center">
  <img src="docs/images/pet-energy-demo.gif" width="800" alt="Desktop pet animation changing with the 5-hour quota" />
</p>

| 5h remaining | State | Visual feedback |
| --- | --- | --- |
| `75%–100%` | Fully charged | Blue-violet energy, happy expression, active glow |
| `45%–74%` | Doing well | Green energy, relaxed expression, gentle floating |
| `20%–44%` | Running low | Orange cue and a shorter energy bar |
| `0%–19%` | Needs a recharge | Red cue, tired expression, low-energy pose |

Built-in choices include a violet fox, dog, rocket, car, and robot. Click the pet for full details, move away to collapse, drag with the left button, or right-click for shortcuts.

### Make the companion yours

Animals, cartoon avatars, personal logos, pixel art, and animated stickers all work well as custom pets. Here are a few original examples designed to remain clear at desktop-widget sizes:

<table>
  <tr>
    <td align="center"><img src="docs/images/custom-pet-cat.png" width="140" alt="Orange cat custom pet example" /><br /><sub>Pixel-style cat</sub></td>
    <td align="center"><img src="docs/images/custom-pet-capybara.png" width="140" alt="Capybara custom pet example" /><br /><sub>Cartoon capybara</sub></td>
    <td align="center"><img src="docs/images/custom-pet-astronaut.png" width="140" alt="Astronaut custom pet example" /><br /><sub>Tiny astronaut</sub></td>
    <td align="center"><img src="docs/images/custom-pet-logo.png" width="140" alt="Abstract logo custom pet example" /><br /><sub>Personal logo</sub></td>
  </tr>
</table>

- Supports transparent `PNG`, `WebP`, and animated `GIF`; square artwork with a clean silhouette works best.
- Imported files are copied into QuotaMate's local configuration directory, so the source file can be moved later.
- Import history makes it easy to switch pets or delete local copies.
- Static artwork keeps its original appearance, animated GIFs keep moving, and the outer energy glow still follows quota.
- Pet size, overall opacity, and always-on-top behavior are configurable.

> [!NOTE]
> Only import artwork you are allowed to use. The four examples above are original demo assets created for this project and do not use third-party brands or characters.

## Dashboard and scheduler

The main window brings together the account plan, reported quota windows, reset times, reset credits, the next scheduled run, and the last update time. Missing quota windows are hidden; other unavailable fields are not guessed.

The scheduler can start one minimal Codex session at multiple local times:

- Runs in a dedicated QuotaMate directory with a read-only sandbox, never in your project directory.
- Does not save conversations or retry automatically; each run is limited to 120 seconds and each schedule runs at most once per day.
- Does not run while the computer is shut down or asleep, or while QuotaMate is fully exited. Missed runs are not replayed.

> [!WARNING]
> Scheduled runs call Codex and may consume a small amount of quota. Leave the schedule empty or disable it if you do not need this feature.

## Download and install

Open [GitHub Releases](https://github.com/yueyisui/QuotaMate/releases/latest) and download the file for your system. v0.2.2 ships for Windows, macOS, and Ubuntu, with Codex and Antigravity · Gemini quota support on all three systems.

| Platform | Current support | Recommended file | Installation |
| --- | --- | --- | --- |
| Windows | Windows 10/11 x64 | [0.2.2 installer](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_x64-setup.exe) | Run the installer, or use the portable EXE from the same release |
| macOS | macOS 10.15+, Apple Silicon | [0.2.2 DMG](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_aarch64.dmg) | Open the DMG and drag QuotaMate into Applications |
| Ubuntu | 22.04 / 24.04 LTS x64 | [0.2.2 DEB](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_amd64.deb) / [AppImage](https://github.com/yueyisui/QuotaMate/releases/download/v0.2.2/QuotaMate_0.2.2_amd64.AppImage) | Prefer `sudo apt install ./QuotaMate_0.2.2_amd64.deb`; see [Ubuntu setup](docs/ubuntu-first-run.md) |

Before launching, make sure the Codex CLI—or a Codex desktop app that includes it—is installed and signed in. Windows also requires the WebView2 Runtime (already present on most Windows 10/11 systems); macOS uses the system WebKit.

> [!WARNING]
> Current packages are not signed with a trusted code-signing certificate. Download only from this repository and verify the SHA-256. Windows may show a SmartScreen prompt. From 0.1.2, macOS apps have a verified complete ad-hoc bundle signature but are not Apple-notarized. Follow the [macOS first-launch instructions](docs/macos-first-run.txt); do not disable system security globally.

### Switching accounts

QuotaMate checks the current local account through official Codex every 5 seconds. A switch or logout clears the old quota and reconnects; startup and network response time determine when fresh data arrives. The dashboard shows a masked email, and Refresh also reloads login state.

Switching only the ChatGPT website account does not switch local Codex credentials. QuotaMate follows the current account in the same Codex configuration directory; it does not monitor multiple accounts simultaneously or all ChatGPT chat quotas.

### First run

1. Confirm that `codex --version` works in a terminal and that Codex is signed in.
2. Launch QuotaMate and wait for the first quota snapshot.
3. Open Settings and choose compact/menu bar mode, desktop pet, or hidden.
4. Adjust the displayed windows, refresh interval, opacity, pet size, and autostart as needed.
5. Closing the main window leaves QuotaMate resident. Use Exit in the menu bar or system tray to quit completely.

## Interaction reference

| Platform and location | Action | Result |
| --- | --- | --- |
| macOS menu bar | Left-click | Toggle the detailed quota panel |
| macOS menu bar | Right-click | Open the shortcut menu |
| macOS Dock | Click the app icon | Restore a closed or minimized main window |
| Ubuntu top bar | Click the indicator | Open the native quota menu |
| Ubuntu quota menu | Click quota row / Open QuotaMate | Open full usage details |
| Windows system tray | Left-click | Open the main window |
| Windows system tray | Right-click | Open the shortcut menu |
| Windows compact widget | Click / drag / right-click | Details / move / shortcut menu |
| Desktop pet | Click / drag / right-click | Details / move / shortcut menu |
| Expanded details | Move the pointer away | Return to compact or pet form |

Hidden mode removes live quota text and the desktop pet while keeping the menu bar/system tray entry available for reopening the app or changing modes.

## Local data and privacy

<p align="center">
  <img src="docs/images/local-data-flow.svg" width="900" alt="QuotaMate local data flow" />
</p>

QuotaMate locates `codex` on the machine, starts the official Codex App Server, and sends quota data to the UI over local Tauri IPC. When enabled, Antigravity monitoring also connects to the current user's running local language server.

- Does not ask you to enter, copy, or import an access token.
- Does not write Authorization headers, cookies, or Codex conversation content.
- Does not upload quota data to a QuotaMate-hosted server or another third-party service.
- Antigravity queries use only loopback ports owned by identified processes. A transient local CSRF session value is used only for these requests, never logged or saved. Google OAuth credential files are not read.
- Keeps settings, custom pet images, and runtime logs locally; likely authentication data is redacted from logs.
- Uses temporary sessions, a dedicated working directory, and a read-only sandbox for scheduled runs.

## FAQ

<details>
<summary><strong>Why does QuotaMate say Codex is unavailable or keep waiting for data?</strong></summary>

Run `codex --version` in a terminal first and confirm the CLI is installed and signed in. Then choose Refresh usage from the menu bar/system tray, or restart QuotaMate.
</details>

<details>
<summary><strong>Why is QuotaMate still running after I close the main window?</strong></summary>

It stays resident to update the menu bar, system tray, or desktop pet. Choose Exit from the shortcut menu to quit completely.
</details>

<details>
<summary><strong>Why is the 5-hour quota or some other information missing?</strong></summary>

Different Codex CLI versions, sign-in methods, and account types can return different fields. QuotaMate displays only reported quota windows, adapting the dashboard, compact mode, and pet for weekly-only accounts. Plan names do not determine which windows appear, and missing data does not imply unlimited quota.
</details>

<details>
<summary><strong>Will schedules run while the computer is off?</strong></summary>

No. Runs are skipped while the computer is shut down or asleep, or while QuotaMate is fully exited, and they are not replayed later.
</details>

## Build from source

Common prerequisites: Node.js, pnpm, Rust stable, and an installed, signed-in Codex CLI.

```bash
pnpm install
pnpm tauri dev
```

### macOS

An Apple Silicon Mac and Xcode Command Line Tools are required:

```bash
pnpm tauri:build:mac
```

Artifacts are written to `artifacts/macos-arm64/`. The script stages the build in a local temporary directory to avoid AppleDouble files created by some external drives.

### Windows

Visual Studio C++ Build Tools (MSVC) are required:

```powershell
pnpm tauri:build:windows
```

Artifacts are written to `artifacts/windows-x64/`, including the NSIS installer and standalone EXE.

### Ubuntu

Build on Ubuntu 22.04 LTS for compatibility with both 22.04 and 24.04:

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf python3 squashfs-tools
pnpm install --frozen-lockfile
pnpm tauri:build:linux
```

Packages, SHA-256 checksums and first-run notes are written to `artifacts/linux-x64/`. Tauri automatically loads the Linux-specific configuration. Windows and macOS packaging settings retain their existing behavior.

Before bundling, the Linux hook verifies the official AppRun launcher's SHA-256 and sets its cached mode to `0755`. After bundling, `unsquashfs` checks the original permissions stored in the AppImage so other users can read files, execute launchers and traverse directories. An AppImage that fails is not exported. Extract-and-run can change permissions and does not replace this check.

GitHub Actions builds Windows x64, Apple Silicon macOS, and Ubuntu x64 from the same source, and validates the installed Linux app on Ubuntu 24.04. Ordinary main pushes, version-tag pushes and manual runs without publication selected produce candidate packages. Download candidates from the corresponding workflow's Artifacts.

Ubuntu 22.04 and 24.04 also check composited Debian and AppImage pet pixels under Xvfb, Openbox, and xcompmgr, covering pet switches, continuous animation, movement, and transparent-area clearing. Screenshots, results, and isolated logs are retained on success or failure in the `linux-visual-ubuntu-22` / `linux-visual-ubuntu-24` Artifacts. Tests use fake Codex responses without accessing a real account.

Before publishing, validate transparency, continuous animation without trails, rapid pet switching, dragging, scaling, expansion/collapse, and close/reopen on a real Ubuntu desktop compositor. NVIDIA fixes also require validation on the affected GPU. Xvfb smoke tests and a running process do not replace these visual checks. After validating candidates from the same source commit, the default publication route is a manual run with `publish` explicitly selected. Alternatively, a main push may add `.github/release-requests/vVERSION-SOURCE12.json`, recording explicit publication authorization, the pinned source commit/tree, both Linux package SHA-256 values and all 32 real-desktop checks for each package. Outside that directory the request tree must equal the pinned source, all four versions and release notes must match, and an existing tag is rejected. An old or modified request cannot trigger publication. Both routes require all platform checks to pass. The manual route can fill missing platform packages on an existing tag without replacing installers; requests only create new versions. `SHA256SUMS` covers every platform's installers. After publication, the original v0.1.4/v0.1.5 notes receive an Ubuntu pet warning linking to the latest release; their original notes and assets remain available.

### Checks

```bash
pnpm build
pnpm test:quota
cargo test --manifest-path src-tauri/Cargo.toml
```

The Linux indicator and scheduler smoke test uses fake Codex responses, isolated configuration, and no account quota:

```bash
sudo apt install xvfb xauth dbus-x11 python3-dbus python3-gi
dbus-run-session -- xvfb-run -a /usr/bin/python3 scripts/linux_smoke.py /path/to/quotamate
```

## Stack and layout

- [Tauri 2](https://tauri.app/) for cross-platform windows, menu bar/system tray, and local IPC
- [Rust](https://www.rust-lang.org/) for Codex App Server integration, configuration, scheduling, and window management
- [React](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/) for the dashboard, widgets, and pets
- [Vite](https://vite.dev/) for frontend development and builds

```text
src/                         React UI, pets, and localization
src-tauri/src/codex/         CLI discovery, App Server, and quota parsing
src-tauri/src/config/        Local configuration and migrations
src-tauri/src/scheduler/     Daily scheduled runs
src-tauri/src/tray/          macOS menu bar, Ubuntu panel and Windows system tray
src-tauri/src/windows/       Main and floating window lifecycle
docs/images/                 README visuals and demo assets
```

## Feedback

QuotaMate is still an early-stage project. Bug reports, feature requests, and UI feedback are welcome in [GitHub Issues](https://github.com/yueyisui/QuotaMate/issues). Remove account credentials and other sensitive information before sharing logs or screenshots.
