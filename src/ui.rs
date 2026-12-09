use crate::checks::*;
use crate::config::Config;
use crate::crawler::{self, Handle, Page};
use eframe::egui::{self, Color32, RichText, Sense, Stroke};
use egui_extras::{Column, TableBuilder};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub const GREEN: Color32 = Color32::from_rgb(76, 154, 42);
pub const GREEN_DARK: Color32 = Color32::from_rgb(40, 100, 24);
pub const RED: Color32 = Color32::from_rgb(200, 50, 50);
pub const ORANGE: Color32 = Color32::from_rgb(214, 120, 20);
pub const BLUE: Color32 = Color32::from_rgb(40, 110, 190);
pub const GREY: Color32 = Color32::from_rgb(110, 120, 115);
const DETAIL_TABS: [&str; 6] = ["URL Details", "Inlinks", "Outlinks", "Image Details", "SERP Snippet", "HTTP Headers"];

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Spider,
    List,
    Serp,
}

pub struct App {
    pub shot: Option<String>,
    pub frame: u32,
    pub shot_req: bool,
    pub url: String,
    pub mode: Mode,
    pub cfg: Config,
    pub handle: Option<Handle>,
    pub pages: Vec<Page>,
    pub sitemap: Vec<String>,
    pub inl: HashMap<String, usize>,
    pub host: String,
    pub ctx: Ctx,
    pub counts: HashMap<(usize, usize), usize>,
    pub issue_rows: Vec<(usize, usize)>,
    pub dirty: bool,
    pub last_calc: Instant,
    pub tab: usize,
    pub filter: usize,
    pub search: String,
    pub focus_search: bool,
    pub selected: Option<usize>,
    pub sel_inlinks: Vec<(String, String, String, bool)>, // from, anchor, position, nofollow
    pub detail_tab: usize,
    pub right_tab: usize,
    pub health: f32,
    pub efficiency: f32,
    pub out_dir: Option<std::path::PathBuf>,
    pub selftest: bool,
    pub tips: bool,
    pub logo: egui::TextureHandle,
    pub tip_cat: usize,
    pub tip_sel: usize,
    pub tip_search: String,
    pub show_right: bool,
    pub show_detail: bool,
    pub dark: bool,
    pub sel_issue: Option<usize>,
    pub issue_prio: usize,
    pub issue_kind: usize,
    pub hidden_cols: HashSet<(String, String)>,
    pub sort: Option<(String, bool)>,
    pub settings_open: bool,
    pub settings_page: usize,
    pub vis: Option<crate::vis::Vis>,
    pub compare: Option<crate::storage::Compare>,
    pub sitemap_dlg: Option<crate::exports::SitemapOpts>,
    pub about: bool,
    pub recent: Vec<String>,
    pub save_path: Option<String>,
    pub test_url: String,
    pub msg: String,
    pub msg_path: Option<std::path::PathBuf>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, shot: Option<String>, crawl: Option<String>, tab: Option<String>) -> Self {
        let mut app = Self {
            shot, frame: 0, shot_req: false, url: String::new(), mode: Mode::Spider, cfg: crate::storage::load_default_config(), handle: None,
            pages: vec![], sitemap: vec![], inl: HashMap::new(), host: String::new(), ctx: Ctx::default(), counts: HashMap::new(),
            issue_rows: vec![], dirty: false, last_calc: Instant::now(), tab: 0, filter: 0, search: String::new(), focus_search: false,
            logo: cc.egui_ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([128, 128], &crate::icon::rgba(128)), egui::TextureOptions::LINEAR),
            selected: None, sel_inlinks: vec![], detail_tab: 0, right_tab: 0, health: 100.0, efficiency: 0.0, out_dir: None, selftest: false, tips: false, tip_cat: 0, tip_sel: 0, tip_search: String::new(), show_right: true, show_detail: true, dark: false,
            sel_issue: None, issue_prio: 0, issue_kind: 0, hidden_cols: HashSet::new(), sort: None, settings_open: false, settings_page: 0,
            vis: None, compare: None, sitemap_dlg: None, about: false, recent: crate::storage::load_recent(), save_path: None,
            test_url: String::new(), msg: "Enter a URL to spider and press Start".into(), msg_path: None,
        };
        app.apply_theme(&cc.egui_ctx);
        // launch options used for automated checks
        let args: Vec<String> = std::env::args().collect();
        let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned());
        if let Some(d) = arg("--selftest") {
            let d = std::path::PathBuf::from(d);
            let _ = std::fs::create_dir_all(&d);
            app.out_dir = Some(d);
            app.selftest = true;
        }
        if args.iter().any(|a| a == "--sitemaps") {
            app.cfg.crawl_linked_sitemaps = true;
        }
        let (vis, settings) = (arg("--vis").and_then(|v| v.parse::<usize>().ok()), arg("--settings").and_then(|v| v.parse::<usize>().ok()));
        if args.iter().any(|a| a == "--tips") {
            app.tips = true;
        }
        if let Some(s) = settings {
            app.open_settings(s);
        }
        if let Some(t) = tab {
            if t == "Issues" { app.right_tab = 1; } else { app.tab = tab_index(&t); }
        }
        if let Some(u) = crawl {
            app.url = u;
            app.start();
        }
        if let Some(k) = vis {
            // give the crawl a moment so the diagram has data
            std::thread::sleep(Duration::from_millis(1500));
            app.sync();
            app.open_vis(k);
        }
        app
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        let mut v = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        if !self.dark {
            v.panel_fill = Color32::from_rgb(246, 248, 246);
            v.extreme_bg_color = Color32::WHITE;
            v.faint_bg_color = Color32::from_rgb(240, 245, 240);
            v.selection.bg_fill = Color32::from_rgb(200, 230, 190);
            v.selection.stroke = Stroke::new(1.0_f32, GREEN_DARK);
            v.widgets.hovered.bg_fill = Color32::from_rgb(222, 236, 218);
        } else {
            v.selection.bg_fill = Color32::from_rgb(50, 90, 40);
        }
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, if self.dark { Color32::from_gray(80) } else { Color32::from_gray(200) });
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, if self.dark { Color32::from_gray(70) } else { Color32::from_gray(215) });
        ctx.set_visuals(v);
        let mut st = (*ctx.style()).clone();
        st.spacing.item_spacing = egui::vec2(8.0, 5.0);
        st.spacing.button_padding = egui::vec2(10.0, 4.0);
        ctx.set_style(st);
    }

    pub fn card(&self) -> Color32 {
        if self.dark { Color32::from_rgb(30, 32, 30) } else { Color32::WHITE }
    }

    // ---------- data ----------
    pub fn sync(&mut self) {
        if let Some(h) = &self.handle {
            let s = h.lock().unwrap();
            if s.pages.len() != self.pages.len() {
                let from = self.pages.len().min(s.pages.len());
                self.pages.extend(s.pages[from..].iter().cloned());
                self.inl = s.inlinks.clone();
                self.sitemap = s.sitemap.clone();
                self.host = s.host.clone();
                self.dirty = true;
            }
        }
        let running = self.running();
        if !running && self.handle.is_some() && self.msg.starts_with("Crawling") {
            self.msg = format!("Crawl complete: {} URLs", self.pages.len());
            self.right_tab = 1;
            self.dirty = true;
        }
        if self.dirty && (!running || self.last_calc.elapsed() > Duration::from_millis(500)) {
            self.recompute();
        }
    }

    pub fn recompute(&mut self) {
        self.dirty = false;
        self.last_calc = Instant::now();
        self.ctx = build_ctx(&self.pages, self.inl.clone(), &self.sitemap, &self.cfg, &self.host);
        self.counts.clear();
        for (ti, t) in TABS.iter().enumerate() {
            for (fi, f) in t.filters.iter().enumerate() {
                let n = self.pages.iter().filter(|p| matches(t.name, f, p, &self.ctx, &self.cfg.prefs)).count();
                self.counts.insert((ti, fi), n);
            }
        }
        self.issue_rows = ISSUES
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let ti = tab_index(s.tab);
                let fi = TABS[ti].filters.iter().position(|f| *f == s.filter)?;
                let n = self.counts.get(&(ti, fi)).copied().unwrap_or(0);
                (n > 0).then_some((i, n))
            })
            .collect();
        self.issue_rows.sort_by_key(|(i, n)| (ISSUES[*i].prio, ISSUES[*i].kind, std::cmp::Reverse(*n)));
        let html = self.pages.iter().filter(|p| p.internal && p.kind == "HTML" && p.status_code > 0).count();
        self.health = health_score(&self.issue_rows, html);
        let fetched = self.pages.iter().filter(|p| p.internal && p.status_code > 0).count().max(1);
        self.efficiency = self.pages.iter().filter(|p| is_html_ok(p) && p.indexability == "Indexable").count() as f32 * 100.0 / fetched as f32;
    }

    pub fn running(&self) -> bool {
        self.handle.as_ref().map(|h| { let s = h.lock().unwrap(); !s.stop && (s.in_flight > 0 || !s.queue.is_empty()) }).unwrap_or(false)
    }

    pub fn cols_for(&self, tab: usize) -> Vec<String> {
        let t = &TABS[tab];
        let mut v: Vec<String> = t.cols.iter().map(|s| s.to_string()).collect();
        let c = &self.cfg;
        match t.name {
            "Internal" => {
                for (on, name) in [(c.ex_meta_keywords, "Meta Keywords 1"), (c.ex_readability, "Flesch Reading Ease"), (c.ex_text_ratio, "Text Ratio"), (c.ex_hash, "Hash"), (c.ex_forms, "Forms"), (c.ex_last_modified, "Last Modified")] {
                    if on { v.push(name.into()); }
                }
            }
            "Custom Search" => v.splice(1..1, self.ctx.search_names.iter().map(|n| format!("Search: {n}"))).for_each(drop),
            "Custom Extraction" => v.splice(1..1, self.ctx.extract_names.iter().map(|n| format!("Extractor: {n}"))).for_each(drop),
            _ => {}
        }
        v.retain(|col| col == "Address" || !self.hidden_cols.contains(&(t.name.to_string(), col.clone())));
        v
    }

    pub fn visible(&self) -> Vec<usize> {
        if self.tab >= TABS.len() {
            return vec![];
        }
        let (t, f) = (&TABS[self.tab], TABS[self.tab].filters[self.filter.min(TABS[self.tab].filters.len() - 1)]);
        let q = self.search.to_lowercase();
        let mut v: Vec<usize> = (0..self.pages.len())
            .filter(|&i| matches(t.name, f, &self.pages[i], &self.ctx, &self.cfg.prefs) && (q.is_empty() || self.pages[i].url.to_lowercase().contains(&q)))
            .collect();
        if let Some((col, asc)) = &self.sort {
            v.sort_by(|&a, &b| {
                let (x, y) = (cell(col, &self.pages[a], &self.ctx), cell(col, &self.pages[b], &self.ctx));
                let o = match (x.parse::<f64>(), y.parse::<f64>()) {
                    (Ok(p), Ok(q)) => p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal),
                    _ => x.to_lowercase().cmp(&y.to_lowercase()),
                };
                if *asc { o } else { o.reverse() }
            });
        }
        v
    }

    pub fn reset(&mut self) {
        if let Some(h) = self.handle.take() { h.lock().unwrap().stop = true; }
        self.pages.clear();
        self.sitemap.clear();
        self.inl.clear();
        self.ctx = Ctx::default();
        self.counts.clear();
        self.issue_rows.clear();
        self.selected = None;
        self.sel_issue = None;
        self.save_path = None;
        self.msg = "Enter a URL to spider and press Start".into();
    }

    pub fn start(&mut self) {
        match self.mode {
            Mode::Serp => return self.start_serp(),
            Mode::List if self.url.trim().is_empty() => return self.pick_url_list(),
            _ => {}
        }
        self.reset();
        let mut cfg = self.cfg.clone();
        cfg.list_mode = self.mode == Mode::List;
        let urls = self.url.replace([',', ' ', ';'], "\n");
        match crawler::start(&urls, cfg) {
            Some(h) => {
                self.host = h.lock().unwrap().host.clone();
                self.handle = Some(h);
                self.msg = if self.mode == Mode::List { "Crawling URL list...".into() } else { "Crawling...".into() };
                self.ctx = build_ctx(&[], HashMap::new(), &[], &self.cfg, &self.host);
                self.dirty = true;
            }
            None => self.msg = "That doesn't look like a valid URL".into(),
        }
    }

    pub fn pick_url_list(&mut self) {
        if let Some(f) = rfd::FileDialog::new().add_filter("URL list", &["txt", "csv"]).pick_file() {
            if let Ok(t) = std::fs::read_to_string(&f) {
                self.url = t.lines().map(|l| l.split(',').next().unwrap_or("").trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
                self.start();
            }
        }
    }

    // SERP mode: lines of "url,title,description" are measured without crawling.
    fn start_serp(&mut self) {
        let Some(f) = rfd::FileDialog::new().add_filter("CSV (url,title,description)", &["csv", "txt"]).pick_file() else { return };
        let Ok(t) = std::fs::read_to_string(&f) else { return };
        self.reset();
        for l in t.lines().filter(|l| !l.trim().is_empty()) {
            let mut it = l.splitn(3, ',').map(|s| s.trim().trim_matches('"').to_string());
            let (url, title, desc) = (it.next().unwrap_or_default(), it.next().unwrap_or_default(), it.next().unwrap_or_default());
            self.pages.push(Page { url, title, desc, internal: true, kind: "HTML".into(), status_code: 200, status: "OK".into(), indexability: "Indexable".into(), ..Default::default() });
        }
        self.msg = format!("SERP mode: {} rows loaded", self.pages.len());
        self.tab = tab_index("Page Titles");
        self.dirty = true;
    }

    pub fn goto(&mut self, tab: usize, filter: usize) {
        self.tab = tab;
        self.filter = filter;
        self.selected = None;
        self.sort = None;
    }

    pub fn select(&mut self, i: usize) {
        self.selected = Some(i);
        let u = self.pages[i].url.clone();
        self.sel_inlinks = self.pages.iter().flat_map(|q| q.link_info.iter().filter(|l| l.target == u).map(|l| (q.url.clone(), l.anchor.clone(), l.position.clone(), l.nofollow))).take(1000).collect();
    }

    pub fn open_url(url: &str) {
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(url).spawn();
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }

    // ---------- widgets ----------
    pub fn tab_btn(ui: &mut egui::Ui, text: RichText, sel: bool) -> bool {
        let r = ui.add(egui::Label::new(if sel { text.color(GREEN).strong() } else { text }).sense(Sense::click()));
        if sel {
            ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 3.0, Stroke::new(2.5_f32, GREEN));
        }
        r.clicked()
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        let running = self.running();
        let fill = self.card();
        egui::TopBottomPanel::top("toolbar").frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(10.0, 8.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let logo = ui.add(egui::ImageButton::new(egui::Image::new((self.logo.id(), egui::vec2(32.0, 32.0)))).rounding(8.0))
                    .on_hover_text("About Tadpole Spider")
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if logo.clicked() { self.about = true; }
                ui.label(RichText::new("Tadpole Spider").size(18.0).strong().color(GREEN));
                ui.add_space(10.0);
                let hint = match self.mode {
                    Mode::Spider => "Enter URL to spider",
                    Mode::List => "Paste URLs to check, or press Upload",
                    Mode::Serp => "SERP mode: press Upload to choose a CSV of url,title,description",
                };
                ui.add_enabled(!running && self.mode != Mode::Serp, egui::TextEdit::singleline(&mut self.url).hint_text(hint).desired_width(420.0).margin(egui::vec2(8.0, 6.0)));
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter)) && !running && self.mode == Mode::Spider && !self.url.is_empty();
                if !running {
                    let label = if self.mode == Mode::Spider { "Start" } else if self.url.trim().is_empty() || self.mode == Mode::Serp { "Upload" } else { "Start" };
                    if ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()).fill(GREEN)).clicked() || enter { self.start(); }
                } else {
                    let paused = self.handle.as_ref().map(|h| h.lock().unwrap().paused).unwrap_or(false);
                    if ui.button(if paused { "Resume" } else { "Pause" }).clicked() {
                        if let Some(h) = &self.handle { let mut s = h.lock().unwrap(); s.paused = !s.paused; }
                    }
                    if ui.button("Stop").clicked() {
                        if let Some(h) = &self.handle { h.lock().unwrap().stop = true; }
                    }
                }
                if ui.button("Clear").clicked() { self.reset(); }
                ui.separator();
                egui::ComboBox::from_id_salt("modebox").selected_text(match self.mode { Mode::Spider => "Spider", Mode::List => "List", Mode::Serp => "SERP" }).width(80.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.mode, Mode::Spider, "Spider");
                    ui.selectable_value(&mut self.mode, Mode::List, "List");
                    ui.selectable_value(&mut self.mode, Mode::Serp, "SERP");
                });
                if ui.button("Settings").clicked() { self.settings_open = true; }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search URLs (Cmd/Ctrl+F)").desired_width(220.0));
                    if self.focus_search { r.request_focus(); self.focus_search = false; }
                });
            });
        });
    }

    fn show_tabs(&mut self, ctx: &egui::Context) {
        let fill = if self.dark { Color32::from_rgb(38, 44, 38) } else { Color32::from_rgb(236, 242, 234) };
        egui::TopBottomPanel::top("tabs").frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(10.0, 7.0))).show(ctx, |ui| {
            egui::ScrollArea::horizontal().id_salt("tabscroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    for (i, t) in TABS.iter().enumerate() {
                        if Self::tab_btn(ui, RichText::new(t.name).size(14.0), self.tab == i) { self.goto(i, 0); }
                    }
                });
            });
        });
    }

    fn show_status(&mut self, ctx: &egui::Context) {
        let running = self.running();
        let total = self.pages.len();
        let queued = self.handle.as_ref().map(|h| h.lock().unwrap().queue.len()).unwrap_or(0);
        let frac = if total > 0 && !running { 1.0 } else if total + queued > 0 { total as f32 / (total + queued) as f32 } else { 0.0 };
        let avg = if total > 0 { self.pages.iter().map(|p| p.response_ms).sum::<u128>() as f64 / total as f64 / 1000.0 } else { 0.0 };
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.msg);
                if let Some(p) = self.msg_path.clone() {
                    if ui.link("Show in folder").clicked() { if let Some(d) = p.parent() { Self::open_url(&d.to_string_lossy()); } }
                }
                ui.separator();
                ui.label(format!("Spider Mode: {} | Avg response {:.2}s | {} of {} URLs", if running { "Crawling" } else { "Idle" }, avg, total, total + queued));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::ProgressBar::new(frac).desired_width(180.0).fill(GREEN).text(format!("{:.0}%", frac * 100.0)));
                });
            });
        });
    }

    fn show_detail(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("detail").resizable(true).min_height(170.0).default_height(210.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                for (i, d) in DETAIL_TABS.iter().enumerate() {
                    if Self::tab_btn(ui, RichText::new(*d), self.detail_tab == i) { self.detail_tab = i; }
                }
            });
            ui.separator();
            let Some(p) = self.selected.and_then(|i| self.pages.get(i)).cloned() else {
                ui.weak("Select a URL in the table to see its details");
                return;
            };
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| match self.detail_tab {
                0 => {
                    egui::Grid::new("det").striped(true).num_columns(2).show(ui, |ui| {
                        for k in ["Address", "Status Code", "Status", "Content Type", "Indexability", "Indexability Status", "Title 1", "Meta Description 1", "Meta Keywords 1", "H1-1", "H2-1", "Canonical Link Element 1", "Meta Robots 1", "Redirect URI", "Word Count", "Flesch Reading Ease", "Text Ratio", "Size (bytes)", "Crawl Depth", "Link Score", "Inlinks", "Outlinks", "Response Time", "Last Modified", "Hash"] {
                            ui.label(RichText::new(k).strong().color(GREY));
                            ui.label(cell(k, &p, &self.ctx));
                            ui.end_row();
                        }
                    });
                }
                1 => {
                    ui.label(RichText::new(format!("{} inlinks", self.sel_inlinks.len())).strong());
                    egui::Grid::new("inl").striped(true).show(ui, |ui| {
                        for h in ["From", "Anchor Text", "Link Position", "Follow"] { ui.label(RichText::new(h).strong().color(GREY)); }
                        ui.end_row();
                        for (f, a, pos, nf) in &self.sel_inlinks { ui.label(f); ui.label(a); ui.label(pos); ui.label(if *nf { "false" } else { "true" }); ui.end_row(); }
                    });
                }
                2 => {
                    ui.label(RichText::new(format!("{} outlinks", p.link_info.len())).strong());
                    egui::Grid::new("outl").striped(true).show(ui, |ui| {
                        for h in ["To", "Type", "Anchor Text", "Link Position", "Follow"] { ui.label(RichText::new(h).strong().color(GREY)); }
                        ui.end_row();
                        for l in &p.link_info { ui.label(&l.target); ui.label(&l.kind); ui.label(&l.anchor); ui.label(&l.position); ui.label(if l.nofollow { "false" } else { "true" }); ui.end_row(); }
                    });
                }
                3 => {
                    ui.label(RichText::new(format!("{} images on this page", p.img_alts.len())).strong());
                    for (u, n) in &p.img_alts {
                        ui.label(format!("{}   alt: {}", u, if *n == 0 { "(missing)".to_string() } else { format!("{n} chars") }));
                    }
                }
                4 => self.serp(ui, &p),
                _ => {
                    egui::Grid::new("hdr").striped(true).show(ui, |ui| {
                        for (k, v) in &p.headers { ui.label(RichText::new(k).strong().color(GREY)); ui.label(v); ui.end_row(); }
                    });
                }
            });
        });
    }

    fn serp(&self, ui: &mut egui::Ui, p: &Page) {
        let l = &self.cfg.prefs;
        let cut = |s: &str, max: usize| if s.chars().count() > max { format!("{}...", s.chars().take(max).collect::<String>().trim_end()) } else { s.to_string() };
        egui::Frame::none().fill(Color32::WHITE).stroke(Stroke::new(1.0_f32, Color32::from_gray(210))).inner_margin(12.0).show(ui, |ui| {
            ui.set_max_width(620.0);
            ui.label(RichText::new(&p.url).size(12.0).color(Color32::from_gray(90)));
            ui.label(RichText::new(cut(&p.title, (l.title_px / PX_PER_CHAR) as usize)).size(18.0).color(Color32::from_rgb(26, 13, 171)));
            ui.label(RichText::new(cut(&p.desc, (l.desc_px / PX_PER_CHAR) as usize)).size(13.0).color(Color32::from_gray(70)));
        });
        ui.add_space(6.0);
        let bar = |ui: &mut egui::Ui, name: &str, w: f32, max: f32, chars: usize, maxc: usize| {
            ui.horizontal(|ui| {
                ui.label(format!("{name}: {chars}/{maxc} chars, {} px (limit {})", w as usize, max as usize));
                ui.add(egui::ProgressBar::new((w / max).min(1.0)).desired_width(220.0).fill(if w > max { RED } else { GREEN }));
            });
        };
        bar(ui, "Title", px(&p.title), l.title_px, p.title.chars().count(), l.title_chars);
        bar(ui, "Description", px(&p.desc), l.desc_px, p.desc.chars().count(), l.desc_chars);
    }

    fn show_right(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("overview").default_width(340.0).min_width(280.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let issues = if self.issue_rows.is_empty() { "Issues".to_string() } else { format!("Issues ({})", self.issue_rows.len()) };
                for (i, n) in ["Overview".to_string(), issues, "Site Structure".to_string()].iter().enumerate() {
                    if Self::tab_btn(ui, RichText::new(n.as_str()).size(14.0), self.right_tab == i) { self.right_tab = i; }
                }
            });
            ui.separator();
            let (a, ex) = (self.pages.iter().filter(|p| p.internal).count(), self.pages.iter().filter(|p| !p.internal).count());
            if self.right_tab == 1 {
                self.issues_panel(ui);
            } else if self.right_tab == 0 {
                ui.label(format!("Internal URLs: {a}     External URLs: {ex}"));
                ui.label(RichText::new(format!("SEO health {:.0}/100 ({})   Crawl efficiency {:.0}%", self.health, grade(self.health), self.efficiency)).color(GREEN).strong());
                ui.separator();
                let mut go = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (ti, t) in TABS.iter().enumerate() {
                        egui::CollapsingHeader::new(t.name).id_salt(("ov", ti)).default_open(ti == 0).show(ui, |ui| {
                            for (fi, f) in t.filters.iter().enumerate() {
                                let n = self.counts.get(&(ti, fi)).copied().unwrap_or(0);
                                if ui.selectable_label(self.tab == ti && self.filter == fi, format!("{f}   {n}")).clicked() { go = Some((ti, fi)); }
                            }
                        });
                    }
                });
                if let Some((t, f)) = go { self.goto(t, f); }
            } else {
                ui.label(RichText::new("URLs by crawl depth").strong());
                let mut depth: HashMap<u32, usize> = HashMap::new();
                for p in self.pages.iter().filter(|p| p.internal && p.kind == "HTML") { *depth.entry(p.depth).or_insert(0) += 1; }
                let max = depth.values().copied().max().unwrap_or(1) as f32;
                let mut ks: Vec<_> = depth.keys().copied().collect();
                ks.sort();
                for k in ks {
                    ui.horizontal(|ui| {
                        ui.label(format!("{k:>2}"));
                        ui.add(egui::ProgressBar::new(depth[&k] as f32 / max).desired_width(170.0).fill(GREEN).text(depth[&k].to_string()));
                    });
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Response codes").strong());
                for (name, f) in [("2xx", 2u16), ("3xx", 3), ("4xx", 4), ("5xx", 5)] {
                    ui.label(format!("{name}: {}", self.pages.iter().filter(|p| p.status_code / 100 == f).count()));
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Content types").strong());
                for k in ["HTML", "JavaScript", "CSS", "Images", "PDF", "Other"] {
                    ui.label(format!("{k}: {}", self.pages.iter().filter(|p| p.kind == k).count()));
                }
            }
        });
    }

    fn issues_panel(&mut self, ui: &mut egui::Ui) {
        if self.pages.is_empty() {
            ui.weak("Crawl a website to see its issues, warnings and opportunities here.");
            return;
        }
        let total = self.pages.len().max(1);
        let sums: Vec<usize> = (0..3).map(|k| self.issue_rows.iter().filter(|(i, _)| ISSUES[*i].kind as usize == k).count()).collect();
        // health card
        let col = if self.health >= 80.0 { GREEN } else if self.health >= 50.0 { ORANGE } else { RED };
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{:.0}", self.health)).size(34.0).strong().color(col));
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("SEO health: grade {}", grade(self.health))).strong());
                ui.label(RichText::new(format!("Crawl efficiency {:.0}% of fetched URLs are indexable pages", self.efficiency)).small().color(GREY));
            });
        });
        ui.add(egui::ProgressBar::new(self.health / 100.0).fill(col).desired_height(8.0));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Issues {}", sums[0])).color(RED).strong());
            ui.label(RichText::new(format!("Warnings {}", sums[1])).color(ORANGE).strong());
            ui.label(RichText::new(format!("Opportunities {}", sums[2])).color(BLUE).strong());
        });
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("kind").width(110.0).selected_text(if self.issue_kind == 0 { "All types" } else { KINDS[self.issue_kind - 1] }).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.issue_kind, 0, "All types");
                for (i, k) in KINDS.iter().enumerate() { ui.selectable_value(&mut self.issue_kind, i + 1, *k); }
            });
            egui::ComboBox::from_id_salt("prio").width(110.0).selected_text(if self.issue_prio == 0 { "All priorities" } else { PRIOS[self.issue_prio - 1] }).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.issue_prio, 0, "All priorities");
                for (i, k) in PRIOS.iter().enumerate() { ui.selectable_value(&mut self.issue_prio, i + 1, *k); }
            });
        });
        ui.horizontal(|ui| {
            if ui.button("Export CSV").clicked() { self.export_issues(); }
            if ui.button("Action plan").on_hover_text("Save a prioritised Markdown checklist of what to fix first").clicked() { self.export_action_plan(); }
        });
        ui.separator();
        let mut rows: Vec<(usize, usize)> = self.issue_rows.iter().copied().filter(|(i, _)| (self.issue_kind == 0 || ISSUES[*i].kind as usize == self.issue_kind - 1) && (self.issue_prio == 0 || ISSUES[*i].prio as usize == self.issue_prio - 1)).collect();
        rows.sort_by(|a, b| impact(b.0, b.1, total).partial_cmp(&impact(a.0, a.1, total)).unwrap_or(std::cmp::Ordering::Equal));
        let mut open = None;
        let list_h = (ui.available_height() - 125.0).max(120.0);
        egui::ScrollArea::vertical().id_salt("issuelist").max_height(list_h).show(ui, |ui| {
            for (i, n) in &rows {
                let s = &ISSUES[*i];
                let color = [RED, ORANGE, BLUE][s.kind as usize];
                ui.horizontal(|ui| {
                    ui.label(RichText::new("o").color(color).strong());
                    let r = ui.selectable_label(self.sel_issue == Some(*i), format!("{}: {}", s.tab, s.filter));
                    if r.clicked() { self.sel_issue = Some(*i); }
                    if r.double_clicked() { open = Some(*i); }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(n.to_string()).strong()); });
                });
            }
            if rows.is_empty() { ui.weak("Nothing found for this filter."); }
        });
        ui.separator();
        match self.sel_issue {
            None => { ui.weak("Click an issue to see what it means and how to fix it. Double-click to list its URLs."); }
            Some(i) => {
                let s = &ISSUES[i];
                let n = self.issue_rows.iter().find(|r| r.0 == i).map(|r| r.1).unwrap_or(0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} - {}", KINDS[s.kind as usize], PRIOS[s.prio as usize])).color([RED, ORANGE, BLUE][s.kind as usize]).strong());
                    ui.label(RichText::new(format!("{n} URLs ({:.1}%)", n as f64 * 100.0 / total as f64)).color(GREY));
                });
                ui.label(RichText::new(s.desc).small());
                ui.label(RichText::new(format!("Fix: {}", s.fix)).small().strong());
                if ui.add(egui::Button::new(RichText::new("View URLs").color(Color32::WHITE)).fill(GREEN)).clicked() { open = Some(i); }
            }
        }
        if let Some(i) = open {
            let ti = tab_index(ISSUES[i].tab);
            if let Some(fi) = TABS[ti].filters.iter().position(|f| *f == ISSUES[i].filter) { self.goto(ti, fi); }
        }
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.add_space(ui.available_height() * 0.18);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Tadpole Spider").size(34.0).strong().color(GREEN));
            ui.label(RichText::new("Crawl a website and find its SEO problems").size(16.0).color(GREY));
            ui.add_space(18.0);
            let hint = match self.mode {
                Mode::Spider => "https://example.com",
                Mode::List => "Paste URLs separated by spaces",
                Mode::Serp => "(SERP mode uses an uploaded CSV)",
            };
            ui.add_enabled(self.mode != Mode::Serp, egui::TextEdit::singleline(&mut self.url).hint_text(hint).desired_width(460.0).margin(egui::vec2(10.0, 9.0)).font(egui::TextStyle::Heading));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 300.0).max(0.0) / 2.0);
                let label = if self.mode == Mode::Spider { "Start crawling" } else if self.url.trim().is_empty() || self.mode == Mode::Serp { "Upload file..." } else { "Start" };
                if ui.add_sized([150.0, 34.0], egui::Button::new(RichText::new(label).color(Color32::WHITE).strong().size(15.0)).fill(GREEN)).clicked() { self.start(); }
                if ui.add_sized([130.0, 34.0], egui::Button::new("Open saved crawl")).clicked() { self.open_crawl(); }
            });
            ui.add_space(22.0);
            ui.weak("1  Enter your site's address     2  Press Start     3  Open the Issues tab to see what to fix");
            ui.weak("Mode (Spider / List / SERP) and every crawl setting are in the toolbar and Configuration menu.");
        });
    }

    fn show_central(&mut self, ctx: &egui::Context) {
        let fill = self.card();
        egui::CentralPanel::default().frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::same(10.0))).show(ctx, |ui| {
            if self.pages.is_empty() && !self.running() {
                self.welcome(ui);
                return;
            }
            let rows = self.visible();
            let tab = self.tab;
            let cols = self.cols_for(tab);
            let tname = TABS[tab].name;
            ui.horizontal(|ui| {
                ui.label(RichText::new(tname).size(16.0).strong().color(GREEN));
                egui::ComboBox::from_id_salt("filter").selected_text(TABS[tab].filters[self.filter]).show_ui(ui, |ui| {
                    for (i, f) in TABS[tab].filters.iter().enumerate() {
                        let n = self.counts.get(&(tab, i)).copied().unwrap_or(0);
                        if ui.selectable_value(&mut self.filter, i, format!("{f} ({n})")).clicked() { self.selected = None; }
                    }
                });
                if ui.button("Export").clicked() { self.export_view(); }
                ui.menu_button("Columns", |ui| {
                    for c in self.base_cols(tab) {
                        let key = (tname.to_string(), c.clone());
                        let mut on = !self.hidden_cols.contains(&key);
                        if c != "Address" && ui.checkbox(&mut on, &c).changed() {
                            if on { self.hidden_cols.remove(&key); } else { self.hidden_cols.insert(key); }
                        }
                    }
                });
                ui.label(RichText::new(format!("{} URLs", rows.len())).color(GREY));
                if tname == "Sitemaps" && !self.ctx.has_sitemap { ui.colored_label(ORANGE, "Enable Configuration > Spider > Crawl > Crawl Linked XML Sitemaps and re-crawl"); }
            });
            ui.add_space(4.0);
            let mut tb = TableBuilder::new(ui).striped(true).resizable(true).sense(Sense::click());
            for (i, _) in cols.iter().enumerate() { tb = tb.column(if i == 0 { Column::initial(330.0).clip(true) } else { Column::initial(130.0).clip(true) }); }
            let mut clicked = None;
            let mut ctx_action: Option<(usize, u8)> = None;
            let mut new_sort = None;
            tb.header(24.0, |mut h| {
                for c in &cols {
                    h.col(|ui| {
                        let arrow = match &self.sort { Some((s, a)) if s == c => if *a { " ^" } else { " v" }, _ => "" };
                        if ui.add(egui::Label::new(RichText::new(format!("{c}{arrow}")).strong().color(GREEN)).sense(Sense::click())).clicked() {
                            new_sort = Some(match &self.sort { Some((s, a)) if s == c => (c.clone(), !*a), _ => (c.clone(), true) });
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, rows.len(), |mut row| {
                    let i = rows[row.index()];
                    row.set_selected(self.selected == Some(i));
                    let p = &self.pages[i];
                    for c in &cols {
                        row.col(|ui| {
                            let s = cell(c, p, &self.ctx);
                            let color = if c == "Status Code" || c == "Status" {
                                match p.status_code { 200..=299 => Some(GREEN), 300..=399 => Some(ORANGE), 400.. => Some(RED), _ => None }
                            } else { None };
                            ui.label(match color { Some(c) => RichText::new(s).color(c), None => RichText::new(s) });
                        });
                    }
                    let r = row.response();
                    if r.clicked() { clicked = Some(i); }
                    r.context_menu(|ui| {
                        if ui.button("Copy URL").clicked() { ctx_action = Some((i, 0)); ui.close_menu(); }
                        if ui.button("Open in Browser").clicked() { ctx_action = Some((i, 1)); ui.close_menu(); }
                        if ui.button("Show Inlinks").clicked() { ctx_action = Some((i, 2)); ui.close_menu(); }
                        if ui.button("Show Outlinks").clicked() { ctx_action = Some((i, 3)); ui.close_menu(); }
                    });
                });
            });
            if rows.is_empty() { ui.add_space(20.0); ui.vertical_centered(|ui| ui.weak("No URLs match this filter")); }
            if let Some(s) = new_sort { self.sort = Some(s); }
            if let Some(i) = clicked { self.select(i); }
            if let Some((i, a)) = ctx_action {
                self.select(i);
                match a {
                    0 => ui.ctx().copy_text(self.pages[i].url.clone()),
                    1 => Self::open_url(&self.pages[i].url),
                    2 => self.detail_tab = 1,
                    _ => self.detail_tab = 2,
                }
            }
        });
    }

    pub fn base_cols(&self, tab: usize) -> Vec<String> {
        let mut v = self.cols_for(tab);
        for c in TABS[tab].cols { if !v.iter().any(|x| x == c) { v.push(c.to_string()); } }
        v
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.frame += 1;
        if self.shot.is_some() {
            ctx.request_repaint();
            if self.frame >= 120 && !self.shot_req {
                self.shot_req = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            let imgs: Vec<_> = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }).collect());
            if let Some(img) = imgs.first() {
                let raw: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Some(path) = &self.shot {
                    if let Some(parent) = std::path::Path::new(path).parent() { let _ = std::fs::create_dir_all(parent); }
                    let _ = image::save_buffer(path, &raw, img.width() as u32, img.height() as u32, image::ColorType::Rgba8);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if self.running() || self.dirty {
            ctx.request_repaint_after(Duration::from_millis(300));
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) { self.focus_search = true; }
        self.sync();
        if self.selftest && self.handle.is_some() && !self.running() && !self.dirty && !self.pages.is_empty() { self.run_selftest(); }
        self.show_menu(ctx);
        self.show_toolbar(ctx);
        self.show_tabs(ctx);
        self.show_status(ctx);
        if self.show_detail && !self.pages.is_empty() { self.show_detail(ctx); }
        if self.show_right && !self.pages.is_empty() { self.show_right(ctx); }
        self.show_central(ctx);
        self.show_windows(ctx);
    }
}
