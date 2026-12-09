use crate::checks::*;
use crate::config::Config;
use crate::crawler::{self, Handle, Page};
use eframe::egui::{self, Color32, RichText, Sense, Stroke};
use egui_extras::{Column, TableBuilder};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

// Slate + emerald palette (UI/UX Pro Max "developer tool" system).
pub const GREEN: Color32 = Color32::from_rgb(22, 163, 74);
pub const RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const ORANGE: Color32 = Color32::from_rgb(245, 158, 11);
pub const BLUE: Color32 = Color32::from_rgb(59, 130, 246);
pub const GREY: Color32 = Color32::from_rgb(100, 116, 139);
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
            selected: None, sel_inlinks: vec![], detail_tab: 0, right_tab: 0, health: 100.0, efficiency: 0.0, out_dir: None, selftest: false, tips: false, tip_cat: 0, tip_sel: 0, tip_search: String::new(), show_right: true, show_detail: true, dark: true,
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
        let d = self.dark;
        let rgb = |dk: [u8; 3], lt: [u8; 3]| { let c = if d { dk } else { lt }; Color32::from_rgb(c[0], c[1], c[2]) };
        let (surface, raised, border, text) = (self.card(), rgb([27, 35, 54], [241, 245, 249]), rgb([39, 52, 73], [226, 232, 240]), rgb([226, 232, 240], [15, 23, 42]));
        let hover = rgb([39, 52, 73], [226, 232, 240]);
        // pin the theme so the OS light/dark setting cannot swap in egui's stock visuals
        ctx.set_theme(if d { egui::Theme::Dark } else { egui::Theme::Light });
        let mut v = if d { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = surface;
        v.window_fill = surface;
        v.extreme_bg_color = rgb([11, 17, 32], [255, 255, 255]);
        v.faint_bg_color = rgb([20, 28, 46], [248, 250, 252]);
        v.code_bg_color = raised;
        v.hyperlink_color = rgb([74, 222, 128], [22, 163, 74]);
        v.selection.bg_fill = soft(GREEN, if d { 60 } else { 40 });
        v.selection.stroke = Stroke::new(1.0_f32, rgb([74, 222, 128], [21, 128, 61]));
        v.window_rounding = 12.0.into();
        v.menu_rounding = 10.0.into();
        v.window_stroke = Stroke::new(1.0_f32, border);
        let sh = |blur: f32| egui::epaint::Shadow { offset: egui::vec2(0.0, 8.0), blur, spread: 0.0, color: Color32::from_black_alpha(if d { 110 } else { 35 }) };
        v.window_shadow = sh(28.0);
        v.popup_shadow = sh(16.0);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = surface;
        w.noninteractive.weak_bg_fill = surface;
        w.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
        w.noninteractive.fg_stroke = Stroke::new(1.0_f32, text);
        w.inactive.bg_fill = raised;
        w.inactive.weak_bg_fill = raised;
        w.inactive.bg_stroke = Stroke::new(1.0_f32, border);
        w.inactive.fg_stroke = Stroke::new(1.0_f32, text);
        w.hovered.bg_fill = hover;
        w.hovered.weak_bg_fill = hover;
        w.hovered.bg_stroke = Stroke::new(1.0_f32, soft(GREEN, 160));
        w.hovered.fg_stroke = Stroke::new(1.5_f32, text);
        w.active.bg_fill = soft(GREEN, 70);
        w.active.weak_bg_fill = soft(GREEN, 70);
        w.active.bg_stroke = Stroke::new(1.0_f32, GREEN);
        w.open.weak_bg_fill = hover;
        for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            s.rounding = 7.0.into();
            s.expansion = 0.0;
        }
        ctx.set_visuals(v);
        let mut st = (*ctx.style()).clone();
        use egui::{FontId, TextStyle};
        st.text_styles = [
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Button, FontId::proportional(13.5)),
            (TextStyle::Heading, FontId::proportional(20.0)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        st.spacing.item_spacing = egui::vec2(8.0, 6.0);
        st.spacing.button_padding = egui::vec2(12.0, 5.0);
        st.spacing.interact_size.y = 26.0;
        st.spacing.menu_margin = egui::Margin::same(8.0);
        st.spacing.window_margin = egui::Margin::same(16.0);
        st.interaction.selectable_labels = false;
        ctx.set_style(st);
    }

    pub fn card(&self) -> Color32 {
        if self.dark { Color32::from_rgb(15, 23, 42) } else { Color32::WHITE }
    }

    /// App background behind cards (one step darker than surfaces).
    pub fn canvas(&self) -> Color32 {
        if self.dark { Color32::from_rgb(11, 17, 32) } else { Color32::from_rgb(241, 245, 249) }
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
    /// Pill-shaped tab: tinted fill when selected, subtle fill on hover.
    pub fn tab_btn(ui: &mut egui::Ui, text: RichText, sel: bool) -> bool {
        let fg = if sel { ui.visuals().selection.stroke.color } else { ui.visuals().weak_text_color() };
        let b = egui::Button::new(if sel { text.color(fg).strong() } else { text.color(fg) })
            .fill(if sel { ui.visuals().selection.bg_fill } else { Color32::TRANSPARENT })
            .stroke(Stroke::NONE)
            .rounding(14.0);
        ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    /// Segmented control (iOS / Linear style) for a small set of exclusive options.
    pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, sel: &mut T, opts: &[(T, &str)]) -> bool {
        let mut changed = false;
        let (track, thumb, border) = (ui.visuals().faint_bg_color, ui.visuals().window_fill, ui.visuals().widgets.noninteractive.bg_stroke);
        egui::Frame::none().fill(track).stroke(border).rounding(9.0).inner_margin(egui::Margin::same(3.0)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, l) in opts {
                    let on = *sel == *v;
                    let txt = RichText::new(*l).size(12.5);
                    let b = egui::Button::new(if on { txt.strong().color(ui.visuals().text_color()) } else { txt.color(ui.visuals().weak_text_color()) })
                        .fill(if on { thumb } else { Color32::TRANSPARENT })
                        .stroke(if on { border } else { Stroke::NONE })
                        .rounding(7.0)
                        .min_size(egui::vec2(58.0, 24.0));
                    if ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on { *sel = *v; changed = true; }
                }
            });
        });
        changed
    }

    pub fn primary(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()).fill(GREEN).stroke(Stroke::NONE).min_size(egui::vec2(0.0, 30.0)))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Rounded card container used for panels, KPI tiles and issue details.
    pub fn card_frame(ui: &egui::Ui) -> egui::Frame {
        egui::Frame::none().fill(ui.visuals().faint_bg_color).stroke(ui.visuals().widgets.noninteractive.bg_stroke).rounding(10.0).inner_margin(egui::Margin::same(12.0))
    }

    /// Full-width clickable row with a colored dot, label and right-aligned count pill.
    pub fn list_row(ui: &mut egui::Ui, sel: bool, dot: Option<Color32>, label: &str, count: Option<usize>, count_color: Color32) -> egui::Response {
        let h = 28.0;
        let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::click());
        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        let vis = ui.visuals();
        if sel { ui.painter().rect_filled(rect, 7.0, vis.selection.bg_fill); } else if r.hovered() { ui.painter().rect_filled(rect, 7.0, vis.widgets.hovered.bg_fill); }
        let mut x = rect.left() + 10.0;
        if let Some(c) = dot { ui.painter().circle_filled(egui::pos2(x + 3.0, rect.center().y), 4.0, c); x += 16.0; }
        let txt = if sel { vis.selection.stroke.color } else { vis.text_color() };
        let n = count.map(|c| c.to_string()).unwrap_or_default();
        let zero = count.unwrap_or(0) == 0;
        let ng = ui.painter().layout_no_wrap(n, egui::FontId::proportional(11.5), if zero { vis.weak_text_color() } else { count_color });
        let pill = egui::Rect::from_min_size(egui::pos2(rect.right() - ng.size().x - 22.0, rect.center().y - 10.0), egui::vec2(ng.size().x + 14.0, 20.0));
        let lg = ui.painter().layout(label.to_string(), egui::FontId::proportional(13.0), txt, (pill.left() - x - 8.0).max(20.0));
        let cut = lg.rows.len() > 1;
        let lg = if cut { ui.painter().layout_no_wrap(label.chars().take(40).collect::<String>() + "…", egui::FontId::proportional(13.0), txt) } else { lg };
        ui.painter().galley(egui::pos2(x, rect.center().y - lg.size().y / 2.0), lg, txt);
        ui.painter().rect_filled(pill, 10.0, if zero { Color32::TRANSPARENT } else { soft(count_color, 34) });
        ui.painter().galley(pill.center() - ng.size() / 2.0, ng, count_color);
        if cut { r.on_hover_text(label) } else { r }
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        let running = self.running();
        let fill = self.card();
        let line = ctx.style().visuals.widgets.noninteractive.bg_stroke;
        egui::TopBottomPanel::top("toolbar").frame(egui::Frame::none().fill(fill).stroke(line).inner_margin(egui::Margin::symmetric(14.0, 10.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let logo = ui.add(egui::ImageButton::new(egui::Image::new((self.logo.id(), egui::vec2(30.0, 30.0)))).rounding(8.0).frame(false))
                    .on_hover_text("About Tadpole Spider")
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if logo.clicked() { self.about = true; }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new("Tadpole Spider").size(15.0).strong());
                    ui.label(RichText::new("SEO crawler").size(11.0).weak());
                });
                ui.add_space(12.0);
                ui.add_enabled_ui(!running, |ui| Self::segmented(ui, &mut self.mode, &[(Mode::Spider, "Spider"), (Mode::List, "List"), (Mode::Serp, "SERP")]))
                    .response.on_hover_text("Spider: crawl a whole site\nList: check only the URLs you paste or upload\nSERP: preview titles and descriptions from a CSV");
                ui.add_space(6.0);
                let hint = match self.mode {
                    Mode::Spider => "🔗  https://example.com",
                    Mode::List => "Paste URLs to check, or press Upload",
                    Mode::Serp => "Press Upload to choose a CSV of url,title,description",
                };
                // leave room for buttons + search on the right; the URL box takes the rest
                let url_w = (ui.available_width() - 560.0).clamp(220.0, 640.0);
                let ur = ui.add_enabled(!running && self.mode != Mode::Serp, egui::TextEdit::singleline(&mut self.url).hint_text(hint).desired_width(url_w).margin(egui::vec2(10.0, 7.0)));
                let enter = ur.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !running && self.mode == Mode::Spider && !self.url.is_empty();
                if !running {
                    let label = if self.mode == Mode::Spider { "▶  Start" } else if self.url.trim().is_empty() || self.mode == Mode::Serp { "⬆  Upload" } else { "▶  Start" };
                    if Self::primary(ui, label).on_hover_text("Start crawl (Enter)").clicked() || enter { self.start(); }
                } else {
                    let paused = self.handle.as_ref().map(|h| h.lock().unwrap().paused).unwrap_or(false);
                    if ui.add(egui::Button::new(if paused { "▶  Resume" } else { "⏸  Pause" }).min_size(egui::vec2(0.0, 30.0))).clicked() {
                        if let Some(h) = &self.handle { let mut s = h.lock().unwrap(); s.paused = !s.paused; }
                    }
                    if ui.add(egui::Button::new(RichText::new("⏹  Stop").color(RED)).min_size(egui::vec2(0.0, 30.0))).clicked() {
                        if let Some(h) = &self.handle { h.lock().unwrap().stop = true; }
                    }
                }
                if ui.add_enabled(!self.pages.is_empty() || running, egui::Button::new("Clear").min_size(egui::vec2(0.0, 30.0))).on_hover_text("Clear results and start over").clicked() { self.reset(); }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(if self.dark { "☀" } else { "🌙" }).min_size(egui::vec2(30.0, 30.0))).on_hover_text("Toggle light / dark theme").clicked() {
                        self.dark = !self.dark;
                        self.apply_theme(ctx);
                    }
                    if ui.add(egui::Button::new("⚙").min_size(egui::vec2(30.0, 30.0))).on_hover_text("Crawl settings (Cmd/Ctrl+,)").clicked() { self.settings_open = true; }
                    ui.add(egui::SelectableLabel::new(self.show_detail, "Details")).on_hover_text("Show / hide the URL details panel").clicked().then(|| self.show_detail = !self.show_detail);
                    ui.add(egui::SelectableLabel::new(self.show_right, "Insights")).on_hover_text("Show / hide the overview & issues panel").clicked().then(|| self.show_right = !self.show_right);
                    ui.add_space(4.0);
                    let r = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍  Search URLs  ⌘F").desired_width(200.0).margin(egui::vec2(10.0, 7.0)));
                    if self.focus_search { r.request_focus(); self.focus_search = false; }
                    if r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { self.search.clear(); r.surrender_focus(); }
                });
            });
        });
    }

    fn show_tabs(&mut self, ctx: &egui::Context) {
        let fill = self.canvas();
        egui::TopBottomPanel::top("tabs").show_separator_line(false).frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(10.0, 6.0))).show(ctx, |ui| {
            // solid bar sits below the tabs instead of floating over them
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::horizontal().id_salt("tabscroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (i, t) in TABS.iter().enumerate() {
                        if Self::tab_btn(ui, RichText::new(t.name).size(13.0), self.tab == i) { self.goto(i, 0); }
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
        let fill = self.canvas();
        egui::TopBottomPanel::bottom("status").frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(14.0, 6.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                // live dot: pulses while crawling
                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
                let t = ui.input(|i| i.time) as f32;
                let dot = if running { soft(GREEN, (150.0 + 105.0 * (t * 4.0).sin()) as u8) } else if total > 0 { GREEN } else { GREY };
                ui.painter().circle_filled(r.center(), 4.0, dot);
                if running { ui.ctx().request_repaint_after(Duration::from_millis(60)); }
                ui.label(RichText::new(&self.msg).size(12.5));
                if let Some(p) = self.msg_path.clone() {
                    if ui.link("Show in folder").clicked() { if let Some(d) = p.parent() { Self::open_url(&d.to_string_lossy()); } }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::ProgressBar::new(frac).desired_width(160.0).desired_height(6.0).fill(GREEN).rounding(3.0));
                    ui.label(RichText::new(format!("{:.0}%", frac * 100.0)).size(12.0).strong());
                    ui.add_space(8.0);
                    let txt = format!("{}  ·  avg {avg:.2}s  ·  {total} / {} URLs", if running { "Crawling" } else { "Idle" }, total + queued);
                    ui.label(RichText::new(txt).size(12.0).weak());
                });
            });
        });
    }

    fn show_detail(&mut self, ctx: &egui::Context) {
        let fill = self.card();
        egui::TopBottomPanel::bottom("detail").resizable(true).min_height(170.0).default_height(230.0).frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(14.0, 10.0))).show(ctx, |ui| {
            let sel = self.selected.and_then(|i| self.pages.get(i)).cloned();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, d) in DETAIL_TABS.iter().enumerate() {
                    if Self::tab_btn(ui, RichText::new(*d).size(12.5), self.detail_tab == i) { self.detail_tab = i; }
                }
                if let Some(p) = &sel {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("↗ Open").on_hover_text("Open in your browser").clicked() { Self::open_url(&p.url); }
                        if ui.small_button("⎘ Copy URL").clicked() { ui.ctx().copy_text(p.url.clone()); self.msg = "URL copied to clipboard".into(); }
                        if let Some(c) = status_color(p.status_code) { pill(ui, p.status_code.to_string(), c); }
                        ui.add(egui::Label::new(RichText::new(&p.url).monospace().weak()).truncate());
                    });
                }
            });
            ui.add_space(4.0);
            let Some(p) = sel else {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| ui.weak("Select a URL in the table to see its details  ·  arrow keys move between rows"));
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
        let fill = self.card();
        egui::SidePanel::right("overview").default_width(370.0).min_width(300.0).frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::same(14.0))).show(ctx, |ui| {
            let issues = if self.issue_rows.is_empty() { "Issues".to_string() } else { format!("Issues · {}", self.issue_rows.len()) };
            let labels = ["Overview".to_string(), issues, "Structure".to_string()];
            Self::segmented(ui, &mut self.right_tab, &[(0, labels[0].as_str()), (1, labels[1].as_str()), (2, labels[2].as_str())]);
            ui.add_space(8.0);
            let (a, ex) = (self.pages.iter().filter(|p| p.internal).count(), self.pages.iter().filter(|p| !p.internal).count());
            if self.right_tab == 1 {
                self.issues_panel(ui);
            } else if self.right_tab == 0 {
                let col = health_color(self.health);
                ui.columns(3, |c| {
                    Self::kpi(&mut c[0], "Health", &format!("{:.0}", self.health), &format!("grade {}", grade(self.health)), col);
                    Self::kpi(&mut c[1], "Internal", &a.to_string(), &format!("{:.0}% indexable", self.efficiency), GREEN);
                    Self::kpi(&mut c[2], "External", &ex.to_string(), "URLs", BLUE);
                });
                ui.add_space(8.0);
                let mut go = None;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for (ti, t) in TABS.iter().enumerate() {
                        egui::CollapsingHeader::new(RichText::new(t.name).strong()).id_salt(("ov", ti)).default_open(ti == 0).show(ui, |ui| {
                            for (fi, f) in t.filters.iter().enumerate() {
                                let n = self.counts.get(&(ti, fi)).copied().unwrap_or(0);
                                if Self::list_row(ui, self.tab == ti && self.filter == fi, None, f, Some(n), GREY).clicked() { go = Some((ti, fi)); }
                            }
                        });
                    }
                });
                if let Some((t, f)) = go { self.goto(t, f); }
            } else {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let bars = |ui: &mut egui::Ui, title: &str, rows: Vec<(String, usize, Color32)>| {
                        Self::card_frame(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(title).strong());
                            ui.add_space(4.0);
                            let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1) as f32;
                            egui::Grid::new(title).num_columns(3).spacing([10.0, 6.0]).show(ui, |ui| {
                                for (k, n, c) in rows {
                                    ui.label(RichText::new(k).weak());
                                    ui.add(egui::ProgressBar::new(n as f32 / max).desired_width(170.0).desired_height(8.0).fill(c).rounding(4.0));
                                    ui.label(RichText::new(n.to_string()).strong());
                                    ui.end_row();
                                }
                            });
                        });
                        ui.add_space(8.0);
                    };
                    let mut depth: HashMap<u32, usize> = HashMap::new();
                    for p in self.pages.iter().filter(|p| p.internal && p.kind == "HTML") { *depth.entry(p.depth).or_insert(0) += 1; }
                    let mut ks: Vec<_> = depth.keys().copied().collect();
                    ks.sort();
                    bars(ui, "URLs by crawl depth", ks.into_iter().map(|k| (format!("Depth {k}"), depth[&k], GREEN)).collect());
                    bars(ui, "Response codes", [("2xx", 2u16, GREEN), ("3xx", 3, ORANGE), ("4xx", 4, RED), ("5xx", 5, RED)].into_iter().map(|(n, f, c)| (n.to_string(), self.pages.iter().filter(|p| p.status_code / 100 == f).count(), c)).collect());
                    bars(ui, "Content types", ["HTML", "JavaScript", "CSS", "Images", "PDF", "Other"].into_iter().map(|k| (k.to_string(), self.pages.iter().filter(|p| p.kind == k).count(), BLUE)).collect());
                });
            }
        });
    }

    fn kpi(ui: &mut egui::Ui, label: &str, value: &str, sub: &str, color: Color32) {
        Self::card_frame(ui).inner_margin(egui::Margin::symmetric(10.0, 8.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(label.to_uppercase()).size(10.5).weak());
            ui.label(RichText::new(value).size(24.0).strong().color(color));
            ui.label(RichText::new(sub).size(11.0).weak());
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
        let col = health_color(self.health);
        Self::card_frame(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{:.0}", self.health)).size(36.0).strong().color(col));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| { ui.label(RichText::new("SEO health").strong()); pill(ui, format!("Grade {}", grade(self.health)), col); });
                    ui.label(RichText::new(format!("{:.0}% of fetched URLs are indexable pages", self.efficiency)).size(11.5).weak());
                });
            });
            ui.add(egui::ProgressBar::new(self.health / 100.0).fill(col).desired_height(6.0).rounding(3.0));
        });
        ui.add_space(6.0);
        // clickable type chips double as the type filter
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (k, (name, c)) in [("Issues", RED), ("Warnings", ORANGE), ("Opportunities", BLUE)].into_iter().enumerate() {
                let on = self.issue_kind == k + 1;
                let b = egui::Button::new(RichText::new(format!("{name}  {}", sums[k])).size(12.5).strong().color(c))
                    .fill(if on { soft(c, 46) } else { soft(c, 18) }).stroke(if on { Stroke::new(1.0_f32, c) } else { Stroke::NONE }).rounding(14.0);
                if ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Click to show only this type").clicked() { self.issue_kind = if on { 0 } else { k + 1 }; }
            }
        });
        ui.horizontal(|ui| {
            let names = ["Any", PRIOS[0], PRIOS[1], PRIOS[2]];
            ui.label(RichText::new("Priority").size(12.0).weak());
            Self::segmented(ui, &mut self.issue_prio, &[(0, names[0]), (1, names[1]), (2, names[2]), (3, names[3])]);
        });
        ui.horizontal(|ui| {
            if ui.small_button("⬇ Export CSV").clicked() { self.export_issues(); }
            if ui.small_button("✔ Action plan").on_hover_text("Save a prioritised Markdown checklist of what to fix first").clicked() { self.export_action_plan(); }
        });
        ui.add_space(4.0);
        let mut rows: Vec<(usize, usize)> = self.issue_rows.iter().copied().filter(|(i, _)| (self.issue_kind == 0 || ISSUES[*i].kind as usize == self.issue_kind - 1) && (self.issue_prio == 0 || ISSUES[*i].prio as usize == self.issue_prio - 1)).collect();
        rows.sort_by(|a, b| impact(b.0, b.1, total).partial_cmp(&impact(a.0, a.1, total)).unwrap_or(std::cmp::Ordering::Equal));
        let mut open = None;
        let list_h = (ui.available_height() - if self.sel_issue.is_some() { 190.0 } else { 60.0 }).max(140.0);
        egui::ScrollArea::vertical().id_salt("issuelist").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (i, n) in &rows {
                let s = &ISSUES[*i];
                let color = [RED, ORANGE, BLUE][s.kind as usize];
                let r = Self::list_row(ui, self.sel_issue == Some(*i), Some(color), &format!("{}: {}", s.tab, s.filter), Some(*n), color);
                if r.clicked() { self.sel_issue = if self.sel_issue == Some(*i) { None } else { Some(*i) }; }
                if r.double_clicked() { open = Some(*i); }
            }
            if rows.is_empty() { ui.add_space(12.0); ui.vertical_centered(|ui| ui.weak("✔  Nothing found for this filter")); }
        });
        ui.add_space(6.0);
        match self.sel_issue {
            None => { ui.label(RichText::new("Click an issue to see how to fix it · double-click to list its URLs").size(11.5).weak()); }
            Some(i) => {
                let s = &ISSUES[i];
                let n = self.issue_rows.iter().find(|r| r.0 == i).map(|r| r.1).unwrap_or(0);
                let c = [RED, ORANGE, BLUE][s.kind as usize];
                Self::card_frame(ui).stroke(Stroke::new(1.0_f32, soft(c, 120))).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        pill(ui, KINDS[s.kind as usize], c);
                        pill(ui, format!("{} priority", PRIOS[s.prio as usize]), GREY);
                        ui.label(RichText::new(format!("{n} URLs · {:.1}%", n as f64 * 100.0 / total as f64)).size(12.0).weak());
                    });
                    ui.label(RichText::new(format!("{}: {}", s.tab, s.filter)).strong());
                    egui::ScrollArea::vertical().id_salt("issuedesc").max_height(90.0).show(ui, |ui| {
                        ui.label(RichText::new(s.desc).size(12.5));
                        ui.label(RichText::new(format!("How to fix: {}", s.fix)).size(12.5).strong());
                    });
                    if Self::primary(ui, "View affected URLs").clicked() { open = Some(i); }
                });
            }
        }
        if let Some(i) = open {
            let ti = tab_index(ISSUES[i].tab);
            if let Some(fi) = TABS[ti].filters.iter().position(|f| *f == ISSUES[i].filter) { self.goto(ti, fi); }
        }
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        let w = 560.0_f32.min(ui.available_width() - 40.0);
        ui.add_space((ui.available_height() * 0.06).max(16.0));
        ui.vertical_centered(|ui| {
            ui.add(egui::Image::new((self.logo.id(), egui::vec2(64.0, 64.0))).rounding(16.0));
            ui.add_space(8.0);
            ui.label(RichText::new("Audit any website in minutes").size(28.0).strong());
            ui.label(RichText::new("Crawl a site, surface its SEO problems, and get a prioritised plan to fix them.").size(14.5).weak());
            ui.add_space(18.0);
            let mut go = false;
            egui::Frame::none().fill(ui.visuals().extreme_bg_color).stroke(Stroke::new(1.0_f32, soft(GREEN, 140))).rounding(12.0).inner_margin(egui::Margin::same(6.0)).show(ui, |ui| {
                ui.set_width(w);
                ui.horizontal(|ui| {
                    let hint = match self.mode {
                        Mode::Spider => "https://example.com",
                        Mode::List => "Paste URLs separated by spaces",
                        Mode::Serp => "SERP mode uses an uploaded CSV of url,title,description",
                    };
                    let label = if self.mode == Mode::Spider { "Start crawl" } else if self.url.trim().is_empty() || self.mode == Mode::Serp { "Upload file…" } else { "Start" };
                    let bw = 130.0;
                    let r = ui.add_enabled(self.mode != Mode::Serp, egui::TextEdit::singleline(&mut self.url).hint_text(hint).frame(false).desired_width(ui.available_width() - bw - 10.0).margin(egui::vec2(8.0, 8.0)).font(egui::FontId::proportional(16.0)));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.url.trim().is_empty() { go = true; }
                    if ui.add_sized([bw, 38.0], egui::Button::new(RichText::new(label).color(Color32::WHITE).strong().size(14.0)).fill(GREEN).stroke(Stroke::NONE).rounding(9.0)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { go = true; }
                });
            });
            if go { self.start(); }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 330.0).max(0.0) / 2.0);
                if ui.button("📂  Open saved crawl").clicked() { self.open_crawl(); }
                if ui.button("⚙  Crawl settings").clicked() { self.settings_open = true; }
                if ui.button("🎓  Tips").clicked() { self.tips = true; }
            });
            if !self.recent.is_empty() {
                ui.add_space(22.0);
                ui.allocate_ui(egui::vec2(w, 0.0), |ui| {
                    ui.label(RichText::new("RECENT CRAWLS").size(10.5).weak());
                    let mut pick = None;
                    for r in self.recent.iter().take(5) {
                        let name = std::path::Path::new(r).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| r.clone());
                        if Self::list_row(ui, false, Some(GREEN), &name, None, GREY).on_hover_text(r).clicked() { pick = Some(r.clone()); }
                    }
                    if let Some(r) = pick { self.open_path(&r); }
                });
            }
            ui.add_space(26.0);
            ui.allocate_ui(egui::vec2(w + 40.0, 0.0), |ui| {
                ui.columns(3, |c| {
                    for (i, (t, d)) in [("Enter a site", "Type a URL, or switch to List to check specific pages."), ("Crawl", "Watch pages stream into the table as they are fetched."), ("Fix", "Open Insights, then Issues, for a ranked to-do list.")].iter().enumerate() {
                        Self::card_frame(&c[i]).show(&mut c[i], |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height(92.0);
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).size(18.0).strong().color(GREEN));
                            ui.label(RichText::new(*t).strong());
                            ui.label(RichText::new(*d).size(12.0).weak());
                            });
                        });
                    }
                });
            });
            ui.add_space(14.0);
            ui.label(RichText::new("⌘F search  ·  arrow keys move rows  ·  ⌘, settings  ·  Esc clear search").size(11.5).weak());
        });
    }

    fn show_central(&mut self, ctx: &egui::Context) {
        let fill = self.card();
        egui::CentralPanel::default().frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(14.0, 10.0))).show(ctx, |ui| {
            if self.pages.is_empty() && !self.running() {
                egui::ScrollArea::vertical().show(ui, |ui| self.welcome(ui));
                return;
            }
            let rows = self.visible();
            let tab = self.tab;
            let cols = self.cols_for(tab);
            let tname = TABS[tab].name;
            ui.horizontal(|ui| {
                ui.label(RichText::new(tname).size(18.0).strong());
                pill(ui, format!("{} URLs", rows.len()), GREY);
                if !self.search.is_empty() {
                    if ui.small_button(format!("✖ search: {}", self.search)).on_hover_text("Clear search").clicked() { self.search.clear(); }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⬇ Export").on_hover_text("Export this view as CSV").clicked() { self.export_view(); }
                    ui.menu_button("☰ Columns", |ui| {
                        for c in self.base_cols(tab) {
                            let key = (tname.to_string(), c.clone());
                            let mut on = !self.hidden_cols.contains(&key);
                            if c != "Address" && ui.checkbox(&mut on, &c).changed() {
                                if on { self.hidden_cols.remove(&key); } else { self.hidden_cols.insert(key); }
                            }
                        }
                    });
                });
            });
            // filter chips: every filter of this tab is one click away, with its count
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for (i, f) in TABS[tab].filters.iter().enumerate() {
                    let n = self.counts.get(&(tab, i)).copied().unwrap_or(0);
                    let on = self.filter == i;
                    let txt = RichText::new(format!("{f}  {n}")).size(12.0);
                    let b = egui::Button::new(if on { txt.strong().color(ui.visuals().selection.stroke.color) } else if n == 0 { txt.weak() } else { txt })
                        .fill(if on { ui.visuals().selection.bg_fill } else { ui.visuals().faint_bg_color })
                        .stroke(if on { Stroke::new(1.0_f32, soft(GREEN, 150)) } else { ui.visuals().widgets.noninteractive.bg_stroke })
                        .rounding(14.0);
                    if ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { self.filter = i; self.selected = None; }
                }
            });
            if tname == "Sitemaps" && !self.ctx.has_sitemap { ui.colored_label(ORANGE, "Enable Configuration > Spider > Crawl > Crawl Linked XML Sitemaps and re-crawl"); }
            ui.add_space(6.0);
            // keyboard: arrow keys move the selection when no text box has focus
            let mut scroll_to = None;
            if ui.memory(|m| m.focused().is_none()) && !rows.is_empty() {
                let (up, down) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
                if up || down {
                    let cur = self.selected.and_then(|s| rows.iter().position(|&r| r == s));
                    let next = match (cur, down) { (None, _) => 0, (Some(c), true) => (c + 1).min(rows.len() - 1), (Some(c), false) => c.saturating_sub(1) };
                    self.select(rows[next]);
                    scroll_to = Some(next);
                }
            }
            let mut clicked = None;
            let mut ctx_action: Option<(usize, u8)> = None;
            let mut new_sort = None;
            // solid (non-overlay) bars so the scrollbars never cover table content
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            // wide tables: the table sits in a horizontal scroll area (shift+wheel or trackpad swipe)
            egui::ScrollArea::horizontal().id_salt("tablehscroll").auto_shrink([false, false]).show(ui, |ui| {
            let mut tb = TableBuilder::new(ui).striped(true).resizable(true).sense(Sense::click()).auto_shrink([false, false]);
            if let Some(r) = scroll_to { tb = tb.scroll_to_row(r, None); }
            for (i, _) in cols.iter().enumerate() { tb = tb.column(if i == 0 { Column::initial(340.0).clip(true) } else { Column::initial(130.0).clip(true) }); }
            tb.header(30.0, |mut h| {
                for c in &cols {
                    h.col(|ui| {
                        let (arrow, on) = match &self.sort { Some((s, a)) if s == c => (if *a { "  ⏶" } else { "  ⏷" }, true), _ => ("", false) };
                        let t = RichText::new(format!("{}{arrow}", c.to_uppercase())).size(11.0).strong();
                        let r = ui.add(egui::Label::new(if on { t.color(GREEN) } else { t.weak() }).sense(Sense::click()).truncate()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Click to sort");
                        if r.clicked() {
                            new_sort = Some(match &self.sort { Some((s, a)) if s == c => (c.clone(), !*a), _ => (c.clone(), true) });
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(28.0, rows.len(), |mut row| {
                    let i = rows[row.index()];
                    row.set_selected(self.selected == Some(i));
                    let p = &self.pages[i];
                    for (ci, c) in cols.iter().enumerate() {
                        row.col(|ui| {
                            let s = cell(c, p, &self.ctx);
                            match status_color(p.status_code) {
                                Some(col) if c == "Status Code" => { pill(ui, s, col); }
                                Some(col) if c == "Status" => { ui.label(RichText::new(s).color(col)); }
                                _ if c == "Indexability" => { ui.label(RichText::new(s.clone()).color(if s == "Indexable" { GREEN } else { ORANGE })); }
                                _ if ci == 0 => { ui.add(egui::Label::new(RichText::new(s).size(13.0)).truncate()); }
                                _ => { ui.add(egui::Label::new(s).truncate()); }
                            }
                        });
                    }
                    let r = row.response();
                    if r.clicked() { clicked = Some(i); }
                    if r.double_clicked() { ctx_action = Some((i, 1)); }
                    r.context_menu(|ui| {
                        if ui.button("⎘  Copy URL").clicked() { ctx_action = Some((i, 0)); ui.close_menu(); }
                        if ui.button("↗  Open in Browser").clicked() { ctx_action = Some((i, 1)); ui.close_menu(); }
                        if ui.button("⬅  Show Inlinks").clicked() { ctx_action = Some((i, 2)); ui.close_menu(); }
                        if ui.button("➡  Show Outlinks").clicked() { ctx_action = Some((i, 3)); ui.close_menu(); }
                    });
                });
            });
            });
            if rows.is_empty() { ui.add_space(20.0); ui.vertical_centered(|ui| ui.weak(if self.running() { "Waiting for URLs that match this filter…" } else { "No URLs match this filter" })); }
            if let Some(s) = new_sort { self.sort = Some(s); }
            if let Some(i) = clicked { self.select(i); }
            if let Some((i, a)) = ctx_action {
                self.select(i);
                match a {
                    0 => { ui.ctx().copy_text(self.pages[i].url.clone()); self.msg = "URL copied to clipboard".into(); }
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
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Comma)) { self.settings_open = true; }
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

pub fn soft(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Small tinted badge, e.g. for status codes and counts.
pub fn pill(ui: &mut egui::Ui, text: impl Into<String>, color: Color32) -> egui::Response {
    egui::Frame::none().fill(soft(color, 34)).rounding(10.0).inner_margin(egui::Margin::symmetric(8.0, 1.0))
        .show(ui, |ui| ui.label(RichText::new(text.into()).size(11.5).strong().color(color))).response
}

fn health_color(h: f32) -> Color32 {
    if h >= 80.0 { GREEN } else if h >= 50.0 { ORANGE } else { RED }
}

fn status_color(code: u16) -> Option<Color32> {
    match code { 200..=299 => Some(GREEN), 300..=399 => Some(ORANGE), 400.. => Some(RED), _ => None }
}
