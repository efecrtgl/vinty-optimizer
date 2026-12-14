<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/banners/vinty-optimizer-readme-banner-dark.png">
    <img src="assets/brand/banners/vinty-optimizer-readme-banner-light.png" width="100%" alt="Vinty Optimizer: see what is happening on your PC, with evidence. Open source, MIT licensed, Windows 10/11.">
  </picture>
</p>

<p align="center">
  <a href="README.md">Türkçe</a> · <b>English</b>
  &nbsp;|&nbsp;
  <a href="https://github.com/efecrtgl/vinty-optimizer/releases/latest"><b>Download</b></a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <a href="https://github.com/efecrtgl/vinty-optimizer/actions/workflows/ci.yml"><img src="https://github.com/efecrtgl/vinty-optimizer/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/efecrtgl/vinty-optimizer/releases/latest"><img src="https://img.shields.io/github/v/release/efecrtgl/vinty-optimizer?label=release&color=A15F00" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-FFB547?labelColor=0B0B0D" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/open%20source-%E2%9C%93-FFB547?labelColor=0B0B0D" alt="Open source">
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0B0B0D" alt="Windows 10 / 11">
</p>

**Vinty Optimizer** shows you, **based on real measurements**, what takes up space on your PC, which folders keep growing, what runs in the background, what Windows recorded in its event logs, and what can be cleaned up safely. It is local and privacy-first.

The modules are connected: a problem is **measured**, Vinty **explains the evidence and its interpretation separately**, a related action is **suggested**, and what you do is **recorded** and, where possible, **undoable**.

> [!IMPORTANT]
> **It is not a generic "PC cleaner"** and makes no exaggerated performance claims. RAM "cleaning", registry cleaning, bulk service disabling and fake scores are deliberately **not** included.

> [!NOTE]
> **Language:** Turkish is the primary language. English covers navigation, common components, number/date formats and update states; page content, backend messages and the detailed documentation in `docs/` are currently Turkish.

<p align="center">
  <img src="assets/brand/animations/vinty-optimizer-tour.gif" width="88%" alt="Vinty Optimizer tour: Overview, Disk Analysis, Cleanup, Insights, Startup and Performance screens">
  <br><sub><i>Real app screens; the computer name and values shown are sample data.</i></sub>
</p>

## 100% open source

The **entire source code** of Vinty Optimizer lives in this repository under the [MIT license](LICENSE). There is no closed component, paid tier, account or telemetry.

- Read it, build it, change it and redistribute it.
- Installers are built by GitHub Actions from this repository; every release ships `SHA256SUMS.txt`.
- Bug reports, ideas and pull requests are welcome: [CONTRIBUTING.md](CONTRIBUTING.md).

<p align="center">
  <img src="assets/brand/mockups/vinty-optimizer-mockup-windows.png" width="88%" alt="Vinty Optimizer windows: Disk Analysis, Cleanup and Insights">
</p>

## Features

| Area | What it does |
|---|---|
| **Overview** | Modular dashboard: live CPU/RAM/network, disks, system events, notifications, recent activity, updates. Widgets can be reordered, widened and hidden. |
| **Vinty suggestions** | Evidence-based suggestions; measured data and the "Vinty interpretation" are shown separately. |
| **Disk Analysis** | Parallel, cancellable scan, treemap, folder browser, every file extension largest first (top folders, largest files and growth per extension), access problems, snapshots and growth tracking. |
| **File Management** | Explorer with metadata, Authenticode signature and SHA-256/BLAKE3 hashes; large, old and duplicate files; empty folders; folder comparison; CSV inventory. |
| **Cleanup** | Risk-classified categories, per-file preview, confirmation, quarantine mode and custom rules (custom rules always move files to quarantine). |
| **Quarantine** | Reversible moves; restore never overwrites an existing file. |
| **Developer** | Project caches such as `node_modules`, `target`, `bin`/`obj` and `.venv`; stale-project filter; npm, pip, Cargo, NuGet and Gradle caches; WSL/Docker virtual disk sizes. Permanent delete or Recycle Bin. |
| **Startup, Processes, Services and Tasks** | Signature checks, process tree and details, safe restart, service dependencies, task history. Critical components are protected. |
| **System History** | Windows event log analysis: categories, timeline, recurring problems, context, TXT/CSV/JSON reports. |
| **Activity History** | Before/after state, confirmation and undo status, export, backend-validated undo. |
| **Performance and Network** | Live charts, power plans, adapters, connectivity test, DNS tools. |
| **Updates** | GitHub Releases, stable/pre-release channel, minisign-verified installation that the user starts. |
| **Settings** | Theme (dark/light/system), language (Turkish/English), monitoring, scanning, retention, data export and validated settings import. |

## Safety and privacy

- Nothing is deleted or changed without your confirmation; every cleanup shows a detailed preview first.
- Protected locations (Windows, Program Files, boot files, user profile roots, the app's own data) are never touched. Paths from the UI must be local drive paths; network paths, `..` segments and junction tricks are rejected.
- The app runs as a standard user. Administrator rights are requested through UAC only for the single command that needs them.
- No account, telemetry, ads or tracking. Data stays in `%LOCALAPPDATA%\VintyOptimizer` (users upgrading from Ivily Optimizer keep using their existing `IvilyOptimizer` folder). The internet is used only for update checks and network diagnostics you start.
- Update installers are verified with a minisign public key embedded in the app.

Details: [SECURITY.md](SECURITY.md).

## Performance

There is no background service. Live monitoring runs only while a page that shows it is open, and polling and animations stop while the window is minimized. Measured idle CPU is **74 % lower** (visible window) and **98 % lower** (minimized) than in 0.2.0. Method and numbers: [docs/PERFORMANS.md](docs/PERFORMANS.md).

## Installation

Download `Vinty Optimizer_x.y.z_x64-setup.exe` from [GitHub Releases](https://github.com/efecrtgl/vinty-optimizer/releases/latest) and run it. A portable `Vinty.Optimizer_x.y.z_x64_tasinabilir.zip` is also available. Installation is per user and does not require administrator rights. Verify downloads against `SHA256SUMS.txt`. Details (Turkish): [docs/KURULUM.md](docs/KURULUM.md).

**System requirements:** Windows 10 (1803 or later) or Windows 11, 64-bit · Microsoft Edge WebView2 Runtime (included in Windows 11; downloaded by the installer if missing) · about 30 MB of disk space.

> [!NOTE]
> **Using Ivily Optimizer 0.2.0?** With 0.3.0 the project was renamed **Vinty Optimizer** and the repository moved to `efecrtgl/vinty-optimizer`. The 0.2.0 updater only accepts packages from the old repository address, so this switch has to be done **once, by hand**: download and run the new installer. It removes the old program, its shortcuts and its startup entry, and keeps your settings, history and quarantined files. Later updates arrive in the app again.
>
> The installer is not Authenticode-signed, so Windows SmartScreen may warn you ("More info" > "Run anyway").

## Architecture

```
Svelte 5 UI (plain JavaScript)   pages · components · state · Vinty suggestions · api.js
            │  invoke / events
Rust core (Tauri 2)              commands → scan · files · cleanup · quarantine · snapshots ·
                                 oplog · sysmgmt (startup, services, tasks, events, signature…)
                                 · monitor · jobs · db · ecosystem (IEP)
```

The UI is Svelte 5 written in **plain JavaScript**; charts are drawn with plain SVG/HTML. The backend is Rust with Tauri 2 and SQLite. Architecture (Turkish): [docs/MIMARI.md](docs/MIMARI.md).

## Development

**Requirements:** Rust stable (1.85+) · Node.js 20+ · Visual Studio C++ Build Tools · WebView2.

```powershell
git clone https://github.com/efecrtgl/vinty-optimizer.git
cd vinty-optimizer
npm install
npm run tauri dev      # development mode
npm run check          # ESLint
npm test               # frontend tests (Vitest)
cd src-tauri; cargo test; cd ..
npm run tauri build    # production build (NSIS installer)
```

Development guide (Turkish): [docs/GELISTIRME.md](docs/GELISTIRME.md).

**Local integration.** Vinty Optimizer is fully standalone. For local tools it offers a read-only command-line protocol (IEP 0.1): `vinty-optimizer.exe --iep describe` prints the app identity, protocol version, capabilities and health as JSON without opening a window. No background service, no network listener. Specification (Turkish): [docs/IEP.md](docs/IEP.md).

## Brand

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/animations/vinty-optimizer-logo-dark.gif">
    <img src="assets/brand/animations/vinty-optimizer-logo-light.gif" width="60%" alt="Vinty | Optimizer logo animation">
  </picture>
</p>

The **Vinty** mark is called **Focus** (*Odak*): a two-stroke V with a signal dot breaking away from it, the one clear insight that comes out of thousands of measurements. The dot is always **Insight Amber** (`#FFB547`). The product name is written **Vinty | Optimizer**. Logos, icons, banners, social images, mockups and usage rules: [`assets/brand/`](assets/brand/README.md).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately via [GitHub security advisories](https://github.com/efecrtgl/vinty-optimizer/security/advisories/new), not as public issues.

## License

[MIT](LICENSE) · Developer: [efecrtgl](https://github.com/efecrtgl). The lettering in the logo is outlined from the Inter typeface (SIL Open Font License 1.1).
