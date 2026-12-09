# Tadpole Spider

A desktop website crawler for SEO audits, written in Rust with [egui](https://github.com/emilk/egui).
Point it at a site, let it crawl, and read the **Issues** panel: it lists what is wrong, how serious it is, and how to fix it.

## Download and install

**Option A: ready-made download (no tools needed).** Open the [Releases page](https://github.com/Venkat2801489/Tadpole-Spider-SEO-Tool/releases), download the zip for your system, unzip, and run it.
- macOS: `TadpoleSpider-macos-apple-silicon.zip` (M1/M2/M3/M4) or `-macos-intel.zip`. Drag `Tadpole Spider.app` to Applications. First launch: right-click the app, choose **Open**, then **Open** again (the app is unsigned).
- Windows: `TadpoleSpider-windows.zip`. Unzip and double-click `tadpole-spider.exe`. If SmartScreen warns, click **More info**, then **Run anyway**.

**Option B: build and install from source (one command).**

1. Get the code:
   ```
   git clone https://github.com/Venkat2801489/Tadpole-Spider-SEO-Tool.git
   cd Tadpole-Spider-SEO-Tool
   ```
2. Run the installer for your system. It installs Rust if missing, builds the app, and adds it to your apps.
   - macOS: `bash install.sh` (creates `~/Applications/Tadpole Spider.app`)
   - Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File .\install.ps1` (creates Start Menu and Desktop shortcuts)
3. Open **Tadpole Spider** from Launchpad/Spotlight (macOS) or the Start Menu (Windows).

**Using an AI agent:** open this repo in the agent and say "install this app". See [AGENTS.md](AGENTS.md).

**Publishing a new release:** `git tag v0.1.0 && git push --tags`. GitHub Actions builds the Mac and Windows downloads.

## Features

- **Crawl modes**: Spider (follow links), List (check pasted or uploaded URLs), SERP (measure title/description lengths from a CSV).
- **Tabs and filters**: Internal, External, Security, Response Codes, URL, Page Titles, Meta Description, H1, H2, Images, Canonicals, Directives, Content, Links, Hreflang, Pagination, Structured Data, Social, Sitemaps, AMP, Validation, Custom Search, Custom Extraction.
- **Issues panel** (right side): every finding with type (Issue / Warning / Opportunity), priority, URL count, description and fix; an **SEO health score** and crawl efficiency; one-click **action plan** (Markdown checklist).
- **Tadpole-only checks**: health score, action plan, social tags (Open Graph / Twitter), links to broken or redirected URLs, weakly linked pages, keyword stuffing, reading ease, heading-level skips, schema types.
- **Configuration** (22 pages): crawl scope, extraction, limits, advanced, preferences, content area, duplicates, robots.txt, URL rewriting, CDNs, include/exclude with a test box, speed, user-agent presets, HTTP headers, custom search/extraction (with recipes), authentication, proxy.
- **Menus**: File (save/open crawls, recent, configuration files), Mode (incl. Compare two crawls), Bulk Export, Reports, Sitemaps (XML and images), Visualisations (tree, force-directed, word clouds), Crawl Analysis, **Learn** (searchable Tips & Tricks with "try it" buttons).
- Sortable and hideable columns, right-click row menu, detail tabs (inlinks, outlinks, images, search-result preview, HTTP headers), dark theme.

## Build and run

Requires a recent stable Rust toolchain.

```
cargo run --release
cargo test
```

## Command-line options (used for automated checks)

| Option | What it does |
|---|---|
| `--crawl <url>` | start crawling as soon as the app opens |
| `--tab <name>` | open a tab (or `Issues` for the right panel) |
| `--sitemaps` | turn on "Crawl Linked XML Sitemaps" |
| `--settings <n>` / `--tips` / `--vis <n>` | open a settings page, the Tips window or a visualisation |
| `--screenshot <file.png>` | draw about 120 frames, save a PNG and exit (window opens without taking focus) |
| `--selftest <folder>` | crawl, run every export and report into the folder, reopen and compare the saved crawl, print a summary and exit 0 (all good) or 1 |

Example: `cargo run --release -- --crawl http://localhost:8000/ --selftest /tmp/out`

## Project layout

```
src/main.rs      window setup and launch options
src/ui.rs        main window: toolbar, tabs, tables, right panel, details, welcome screen
src/menus.rs     menu bar, settings window, dialogs
src/crawler.rs   threaded crawler and HTML analysis
src/config.rs    every crawl setting (saved/loaded as JSON)
src/checks.rs    tabs, filters, issue catalogue, health score
src/exports.rs   CSV exports, reports, sitemaps, action plan, self-test
src/storage.rs   save/open crawls, configuration files, compare
src/vis.rs       visualisations
src/tips.rs      Tips & Tricks lessons and recipes
MECHANICS.md     where numbers and rules come from (found in the reference app vs. estimated)
```

## Not included

JavaScript rendering, spelling and grammar checks, Google/Ahrefs/Moz integrations, scheduled crawls, screenshots, XPath extraction. These need browser engines, dictionaries or online accounts.

## Notes

- Pixel widths for titles and descriptions use an average-character estimate (9.35 px per character), not real font metrics.
- Issue types/priorities and the health-score formula are this project's own design.
- Crawl only sites you own or have permission to crawl, and keep the speed settings polite.
- No licence file is included yet: add one before publishing.
