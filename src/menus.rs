use crate::checks::*;
use crate::config::{CustomExtract, CustomSearch};
use crate::exports::{SitemapOpts, FREQS};
use crate::storage::CATS;
use crate::ui::{App, Mode, GREEN, GREY, ORANGE};
use crate::vis::KINDS as VIS;
use eframe::egui::{self, RichText};

pub const PAGES: [&str; 22] = [
    "Crawl", "Extraction", "Limits", "Rendering", "Advanced", "Preferences", "Content Area", "Duplicates", "Spelling & Grammar", "robots.txt", "URL Rewriting",
    "CDNs", "Include", "Exclude", "Speed", "User-Agent", "HTTP Header", "Custom Search", "Custom Extraction", "API Access", "Authentication", "System",
];
const GROUPS: [(usize, &str); 3] = [(0, "SPIDER"), (6, "CONTENT"), (9, "OTHER")];

fn cb(ui: &mut egui::Ui, v: &mut bool, l: &str) {
    ui.checkbox(v, l);
}
fn limit(ui: &mut egui::Ui, on: &mut bool, v: &mut usize, l: &str) {
    ui.horizontal(|ui| {
        ui.checkbox(on, l);
        ui.add_enabled(*on, egui::DragValue::new(v).speed(1.0));
    });
}
fn num<T: egui::emath::Numeric>(ui: &mut egui::Ui, l: &str, v: &mut T) {
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(v));
        ui.label(l);
    });
}
fn text(ui: &mut egui::Ui, v: &mut String, rows: usize) {
    ui.add(egui::TextEdit::multiline(v).desired_rows(rows).desired_width(f32::INFINITY));
}

impl App {
    pub fn open_settings(&mut self, page: usize) {
        self.settings_page = page;
        self.settings_open = true;
    }

    pub fn show_menu(&mut self, ctx: &egui::Context) {
        let running = self.running();
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New").clicked() { self.reset(); ui.close_menu(); }
                    if ui.button("Open...").clicked() { self.open_crawl(); ui.close_menu(); }
                    ui.menu_button("Open Recent", |ui| {
                        if self.recent.is_empty() { ui.weak("(none)"); }
                        for r in self.recent.clone() {
                            if ui.button(&r).clicked() { self.open_path(&r); ui.close_menu(); }
                        }
                        if !self.recent.is_empty() && ui.button("Clear").clicked() { self.clear_recent(); ui.close_menu(); }
                    });
                    ui.separator();
                    if ui.add_enabled(!self.pages.is_empty(), egui::Button::new("Save")).clicked() { self.save_crawl(false); ui.close_menu(); }
                    if ui.add_enabled(!self.pages.is_empty(), egui::Button::new("Save As...")).clicked() { self.save_crawl(true); ui.close_menu(); }
                    ui.separator();
                    if ui.button("Export...").clicked() { self.export_view(); ui.close_menu(); }
                    if ui.button("Import URL list...").clicked() { self.mode = Mode::List; self.pick_url_list(); ui.close_menu(); }
                    ui.separator();
                    ui.menu_button("Configuration", |ui| {
                        if ui.button("Load...").clicked() { self.load_config(); ui.close_menu(); }
                        if ui.button("Save As...").clicked() { self.save_config_as(); ui.close_menu(); }
                        if ui.button("Save Current Configuration as Default").clicked() { self.save_default_config(); ui.close_menu(); }
                        if ui.button("Clear Default Configuration").clicked() { self.clear_default_config(); ui.close_menu(); }
                    });
                    ui.add_enabled(false, egui::Button::new("Scheduling (not in this version)"));
                    ui.separator();
                    if ui.button("Exit").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.button("Find...").clicked() { self.focus_search = true; ui.close_menu(); }
                    if ui.add_enabled(self.selected.is_some(), egui::Button::new("Copy Selected URL")).clicked() {
                        if let Some(i) = self.selected { ctx.copy_text(self.pages[i].url.clone()); }
                        ui.close_menu();
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_right, "Overview panel");
                    ui.checkbox(&mut self.show_detail, "Details panel");
                    if ui.checkbox(&mut self.dark, "Dark theme").changed() { self.apply_theme(ctx); }
                    if ui.button("Reset Columns for All Tables").clicked() { self.hidden_cols.clear(); self.sort = None; ui.close_menu(); }
                    if ui.button("Reset Tabs").clicked() { self.goto(0, 0); ui.close_menu(); }
                });
                ui.menu_button("Mode", |ui| {
                    ui.add_enabled_ui(!running, |ui| {
                        if ui.radio_value(&mut self.mode, Mode::Spider, "Spider").clicked() { ui.close_menu(); }
                        if ui.radio_value(&mut self.mode, Mode::List, "List").clicked() { ui.close_menu(); }
                        if ui.radio_value(&mut self.mode, Mode::Serp, "SERP").clicked() { ui.close_menu(); }
                        if ui.add_enabled(!self.pages.is_empty(), egui::Button::new("Compare...")).clicked() { self.compare_with(); ui.close_menu(); }
                    });
                });
                ui.menu_button("Configuration", |ui| {
                    ui.menu_button("Spider", |ui| {
                        for (i, n) in PAGES.iter().enumerate().take(6) {
                            if ui.button(*n).clicked() { self.open_settings(i); ui.close_menu(); }
                        }
                    });
                    ui.menu_button("Content", |ui| {
                        for i in 6..9 { if ui.button(PAGES[i]).clicked() { self.open_settings(i); ui.close_menu(); } }
                    });
                    for (i, n) in [(9, "robots.txt"), (10, "URL Rewriting"), (11, "CDNs"), (12, "Include"), (13, "Exclude"), (14, "Speed"), (15, "User-Agent"), (16, "HTTP Header")] {
                        if ui.button(n).clicked() { self.open_settings(i); ui.close_menu(); }
                    }
                    ui.menu_button("Custom", |ui| {
                        if ui.button("Search").clicked() { self.open_settings(17); ui.close_menu(); }
                        if ui.button("Extraction").clicked() { self.open_settings(18); ui.close_menu(); }
                    });
                    if ui.button("API Access").clicked() { self.open_settings(19); ui.close_menu(); }
                    if ui.button("Authentication").clicked() { self.open_settings(20); ui.close_menu(); }
                    if ui.button("System").clicked() { self.open_settings(21); ui.close_menu(); }
                });
                ui.menu_button("Bulk Export", |ui| {
                    ui.menu_button("Links", |ui| {
                        if ui.button("All Inlinks and Outlinks").clicked() { self.export_links(0); ui.close_menu(); }
                        if ui.button("All Anchor Text").clicked() { self.export_links(1); ui.close_menu(); }
                        if ui.button("External Links").clicked() { self.export_links(2); ui.close_menu(); }
                    });
                    ui.menu_button("Response Codes", |ui| {
                        for f in &TABS[tab_index("Response Codes")].filters[1..] {
                            if ui.button(format!("{f} Inlinks")).clicked() { self.export_filter_inlinks("Response Codes", f); ui.close_menu(); }
                        }
                    });
                    ui.menu_button("Images", |ui| {
                        if ui.button("All Image Inlinks").clicked() { self.export_links(3); ui.close_menu(); }
                        for f in &TABS[tab_index("Images")].filters[1..] {
                            if ui.button(format!("{f} Inlinks")).clicked() { self.export_filter_inlinks("Images", f); ui.close_menu(); }
                        }
                    });
                    for t in ["Security", "URL", "Page Titles", "Meta Description", "H1", "H2", "Canonicals", "Directives", "Content", "Links", "Hreflang", "Pagination", "Structured Data", "Sitemaps", "AMP", "Validation"] {
                        ui.menu_button(t, |ui| {
                            for f in &TABS[tab_index(t)].filters[1..] {
                                if ui.button(*f).clicked() { self.export_filter(t, f); ui.close_menu(); }
                            }
                        });
                    }
                    ui.separator();
                    if ui.button("Queued URLs").clicked() { self.export_queued(); ui.close_menu(); }
                    if ui.button("All HTTP Response Headers").clicked() { self.export_headers(); ui.close_menu(); }
                    if ui.button("Issues > All (one file per issue)").clicked() { self.export_all_issues(); ui.close_menu(); }
                });
                ui.menu_button("Reports", |ui| {
                    if ui.button("Crawl Overview").clicked() { self.report_overview(); ui.close_menu(); }
                    if ui.button("Issues Overview").clicked() { self.export_issues(); ui.close_menu(); }
                    if ui.button("SEO Action Plan (Markdown)").clicked() { self.export_action_plan(); ui.close_menu(); }
                    ui.menu_button("Redirects", |ui| {
                        if ui.button("All Redirects").clicked() { self.report_redirects(false, false); ui.close_menu(); }
                        if ui.button("Redirect Chains").clicked() { self.report_redirects(true, false); ui.close_menu(); }
                        if ui.button("Redirect & Canonical Chains").clicked() { self.report_redirects(true, true); ui.close_menu(); }
                    });
                    ui.menu_button("Canonicals", |ui| {
                        if ui.button("Canonical Chains").clicked() { self.report_canonicals(false); ui.close_menu(); }
                        if ui.button("Non-Indexable Canonicals").clicked() { self.report_canonicals(true); ui.close_menu(); }
                    });
                    ui.menu_button("Hreflang", |ui| {
                        for (k, n) in ["All hreflang URLs", "Missing Return Links", "Non-200 hreflang URLs", "Unlinked hreflang URLs"].iter().enumerate() {
                            if ui.button(*n).clicked() { self.report_hreflang(k as u8); ui.close_menu(); }
                        }
                    });
                    ui.menu_button("Pagination", |ui| {
                        if ui.button("Non-200 Pagination URLs").clicked() { self.report_pagination(false); ui.close_menu(); }
                        if ui.button("Unlinked Pagination URLs").clicked() { self.report_pagination(true); ui.close_menu(); }
                    });
                    if ui.button("Insecure Content").clicked() { self.report_insecure(); ui.close_menu(); }
                    if ui.button("SERP Summary").clicked() { self.report_serp(); ui.close_menu(); }
                    if ui.button("Orphan Pages").clicked() { self.export_filter("Sitemaps", "Orphan URLs"); ui.close_menu(); }
                    if ui.button("Structured Data Summary").clicked() { self.report_structured_data(); ui.close_menu(); }
                    if ui.button("HTTP Header Summary").clicked() { self.report_header_summary(); ui.close_menu(); }
                });
                ui.menu_button("Sitemaps", |ui| {
                    if ui.button("XML Sitemap...").clicked() { self.sitemap_dlg = Some(SitemapOpts::new(false)); ui.close_menu(); }
                    if ui.button("Images Sitemap...").clicked() { self.sitemap_dlg = Some(SitemapOpts::new(true)); ui.close_menu(); }
                });
                ui.menu_button("Visualisations", |ui| {
                    for (i, n) in VIS.iter().enumerate() {
                        if ui.button(*n).clicked() { self.open_vis(i); ui.close_menu(); }
                    }
                });
                ui.menu_button("Crawl Analysis", |ui| {
                    if ui.button("Start").clicked() { self.recompute(); self.msg = "Crawl analysis complete (link score, duplicates, orphans and sitemap checks are up to date)".into(); ui.close_menu(); }
                    ui.add_enabled(false, egui::Button::new("Stop (analysis runs instantly)"));
                    ui.label(RichText::new("Configure: all analyses are always on").color(GREY));
                });
                ui.menu_button("Learn", |ui| {
                    if ui.button("Tips & Tricks (use it like a pro)").clicked() { self.tips = true; ui.close_menu(); }
                    ui.separator();
                    for (i, c) in crate::tips::CATS.iter().enumerate() {
                        if ui.button(*c).clicked() {
                            self.tips = true;
                            self.tip_sel = crate::tips::LESSONS.iter().position(|l| l.cat == *c).unwrap_or(0);
                            self.tip_cat = i;
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("About Tadpole Spider").clicked() { self.about = true; ui.close_menu(); }
                });
            });
        });
    }

    pub fn show_windows(&mut self, ctx: &egui::Context) {
        if self.settings_open { self.settings_window(ctx); }
        if self.tips { self.show_tips(ctx); }
        self.show_vis(ctx);
        if self.about {
            egui::Window::new("About Tadpole Spider").open(&mut self.about).collapsible(false).show(ctx, |ui| {
                ui.label(RichText::new("Tadpole Spider 1.0").strong().size(18.0).color(GREEN));
                ui.label("A website crawler for SEO audits: spider a site, list its issues, export reports and sitemaps.");
            });
        }
        if let Some(mut o) = self.sitemap_dlg.take() {
            let mut keep = true;
            let mut go = false;
            egui::Window::new(if o.images { "Images Sitemap" } else { "XML Sitemap" }).collapsible(false).show(ctx, |ui| {
                ui.label(RichText::new("Pages").strong());
                ui.checkbox(&mut o.noindex, "Include noindex pages");
                ui.checkbox(&mut o.canonicalised, "Include canonicalised URLs");
                ui.checkbox(&mut o.paginated, "Include paginated URLs");
                ui.checkbox(&mut o.pdf, "Include PDFs");
                ui.checkbox(&mut o.non200, "Include non-200 responses");
                ui.separator();
                ui.checkbox(&mut o.lastmod, "Include <lastmod> (from the Last-Modified header)");
                ui.checkbox(&mut o.priority, "Include <priority> (from crawl depth)");
                egui::ComboBox::from_label("<changefreq>").selected_text(FREQS[o.changefreq]).show_ui(ui, |ui| {
                    for (i, f) in FREQS.iter().enumerate() { ui.selectable_value(&mut o.changefreq, i, *f); }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new("Save sitemap...").color(egui::Color32::WHITE)).fill(GREEN)).clicked() { go = true; keep = false; }
                    if ui.button("Cancel").clicked() { keep = false; }
                });
            });
            if go { self.make_sitemap(&o); }
            if keep { self.sitemap_dlg = Some(o); }
        }
        if self.compare.is_some() { self.compare_window(ctx); }
    }

    fn compare_window(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut export = false;
        let Some(c) = &mut self.compare else { return };
        egui::Window::new("Compare crawls").open(&mut open).default_size([860.0, 480.0]).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, n) in CATS.iter().enumerate() {
                    let k = c.rows.iter().filter(|r| r.0 == *n).count();
                    if ui.selectable_label(c.cat == i, format!("{n} ({k})")).clicked() { c.cat = i; }
                }
                if ui.button("Export").clicked() { export = true; }
            });
            ui.separator();
            egui::ScrollArea::both().show(ui, |ui| {
                egui::Grid::new("cmp").striped(true).show(ui, |ui| {
                    for h in ["Address", "Previous", "Current"] { ui.label(RichText::new(h).strong().color(GREEN)); }
                    ui.end_row();
                    for r in c.rows.iter().filter(|r| r.0 == CATS[c.cat]).take(2000) { ui.label(&r.1); ui.label(&r.2); ui.label(&r.3); ui.end_row(); }
                });
            });
        });
        if export {
            let mut out = String::from("Category,Address,Previous,Current\n");
            for r in &self.compare.as_ref().unwrap().rows { out += &format!("\"{}\",\"{}\",\"{}\",\"{}\"\n", r.0, r.1.replace('"', "\"\""), r.2.replace('"', "\"\""), r.3.replace('"', "\"\"")); }
            self.save_text("crawl_comparison.csv", out);
        }
        if !open { self.compare = None; }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let running = self.running();
        let mut open = true;
        egui::Window::new("Configuration").open(&mut open).default_size([860.0, 560.0]).show(ctx, |ui| {
            if running { ui.colored_label(ORANGE, "Configuration cannot be changed once a crawl has started. Stop or clear the crawl to edit."); }
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(160.0);
                    egui::ScrollArea::vertical().id_salt("setnav").show(ui, |ui| {
                        for (i, n) in PAGES.iter().enumerate() {
                            if let Some((_, g)) = GROUPS.iter().find(|(s, _)| *s == i) { ui.add_space(6.0); ui.label(RichText::new(*g).small().color(GREY)); }
                            if ui.selectable_label(self.settings_page == i, *n).clicked() { self.settings_page = i; }
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical().id_salt("setbody").max_height(500.0).show(ui, |ui| {
                        ui.heading(PAGES[self.settings_page]);
                        ui.add_enabled_ui(!running, |ui| self.settings_body(ui));
                    });
                });
            });
        });
        self.settings_open = open;
        if !open { self.dirty = true; }
    }

    fn settings_body(&mut self, ui: &mut egui::Ui) {
        let c = &mut self.cfg;
        match self.settings_page {
            0 => {
                ui.label(RichText::new("Crawl").strong());
                for (v, l) in [(&mut c.crawl_images, "Images"), (&mut c.crawl_css, "CSS"), (&mut c.crawl_js, "JavaScript"), (&mut c.crawl_internal_links, "Internal Hyperlinks"), (&mut c.crawl_external_links, "External Links"),
                    (&mut c.crawl_canonicals, "Canonicals"), (&mut c.crawl_pagination, "Pagination (Rel Next/Prev)"), (&mut c.crawl_hreflang, "Hreflang"), (&mut c.crawl_amp, "AMP"), (&mut c.crawl_meta_refresh, "Meta Refresh"), (&mut c.crawl_iframes, "iframes")] { cb(ui, v, l); }
                ui.separator();
                for (v, l) in [(&mut c.check_links_outside_folder, "Check Links Outside of Start Folder"), (&mut c.crawl_outside_folder, "Crawl Outside of Start Folder"), (&mut c.crawl_all_subdomains, "Crawl All Subdomains"),
                    (&mut c.follow_internal_nofollow, "Follow Internal \"nofollow\""), (&mut c.follow_external_nofollow, "Follow External \"nofollow\""),
                    (&mut c.auto_discover_sitemaps, "Auto Discover XML Sitemaps via robots.txt"), (&mut c.crawl_linked_sitemaps, "Crawl Linked XML Sitemaps")] { cb(ui, v, l); }
                ui.label("Crawl These Sitemaps (one per line):");
                text(ui, &mut c.sitemap_urls, 3);
            }
            1 => {
                ui.label("Extra data kept for each page and shown as optional columns:");
                for (v, l) in [(&mut c.ex_meta_keywords, "Meta Keywords"), (&mut c.ex_readability, "Readability (Flesch Reading Ease)"), (&mut c.ex_text_ratio, "Text to Code Ratio"), (&mut c.ex_hash, "Hash Value"), (&mut c.ex_forms, "Forms"),
                    (&mut c.ex_last_modified, "Last Modified"), (&mut c.ex_json_ld, "JSON-LD"), (&mut c.ex_microdata, "Microdata")] { cb(ui, v, l); }
                ui.weak("Page title, description, H1, H2, indexability, word count, size, response time, robots and HTTP headers are always collected.");
            }
            2 => {
                limit(ui, &mut c.limit_total, &mut c.max_urls, "Limit Crawl Total");
                ui.horizontal(|ui| { ui.checkbox(&mut c.limit_depth, "Limit Crawl Depth"); ui.add_enabled(c.limit_depth, egui::DragValue::new(&mut c.max_depth)); });
                limit(ui, &mut c.limit_per_depth, &mut c.max_per_depth, "Limit URLs Per Crawl Depth");
                limit(ui, &mut c.limit_folder_depth, &mut c.max_folder_depth, "Limit Max Folder Depth");
                limit(ui, &mut c.limit_query_strings, &mut c.max_query_strings, "Limit Number of Query Strings");
                num(ui, "Max Redirects to Follow", &mut c.max_redirects);
                limit(ui, &mut c.limit_url_length, &mut c.max_url_length, "Max URL Length to Crawl");
                num(ui, "Max Links per URL to Crawl", &mut c.max_links_per_url);
                num(ui, "Max Page Size (KB) to Crawl", &mut c.max_page_kb);
            }
            3 => { ui.label("JavaScript rendering is not available in Tadpole Spider 1.0: pages are crawled as Text Only (the raw HTML)."); }
            4 => {
                for (v, l) in [(&mut c.ignore_non_indexable_for_issues, "Ignore Non-Indexable URLs for Issues"), (&mut c.ignore_paginated_for_duplicates, "Ignore Paginated URLs for Duplicate Filters"),
                    (&mut c.always_follow_redirects, "Always Follow Redirects"), (&mut c.always_follow_canonicals, "Always Follow Canonicals"), (&mut c.respect_noindex, "Respect noindex"),
                    (&mut c.respect_canonical, "Respect Canonicals"), (&mut c.respect_hsts, "Respect HSTS Policy"), (&mut c.extract_srcset, "Extract Images from srcset Attribute"), (&mut c.crawl_fragments, "Crawl Fragment Identifiers")] { cb(ui, v, l); }
                num(ui, "Response Timeout (secs)", &mut c.timeout_s);
                num(ui, "5xx Response Retries", &mut c.retries_5xx);
            }
            5 => {
                let l = &mut c.prefs;
                ui.label(RichText::new("Page Title Width").strong());
                num(ui, "Characters (max)", &mut l.title_chars); num(ui, "Characters (min)", &mut l.title_min_chars);
                num(ui, "Pixels (max)", &mut l.title_px); num(ui, "Pixels (min)", &mut l.title_min_px);
                ui.label(RichText::new("Meta Description Width").strong());
                num(ui, "Characters (max)", &mut l.desc_chars); num(ui, "Characters (min)", &mut l.desc_min_chars);
                num(ui, "Pixels (max)", &mut l.desc_px); num(ui, "Pixels (min)", &mut l.desc_min_px);
                ui.separator();
                num(ui, "High External Outlinks", &mut l.high_ext_outlinks);
                num(ui, "High Internal Outlinks", &mut l.high_int_outlinks);
                num(ui, "High Crawl Depth", &mut l.high_depth);
                ui.label("Non-Descriptive Anchor Text (comma separated):");
                ui.text_edit_singleline(&mut l.non_descriptive);
                num(ui, "Max URL Length Chars", &mut l.url_chars);
                num(ui, "Max H1 / H2 Length Chars", &mut l.h_chars);
                num(ui, "Max Image Alt Text Chars", &mut l.alt_chars);
                num(ui, "Max Image Size Kilobytes", &mut l.img_kb);
                num(ui, "Low Content Word Count", &mut l.low_words);
                if ui.button("Reset to defaults").clicked() { *l = Default::default(); }
            }
            6 => {
                ui.label("CSS selectors (comma separated) left out of the content area when counting words, duplicates and readability:");
                ui.text_edit_singleline(&mut c.content_exclude);
            }
            7 => {
                cb(ui, &mut c.only_indexable_duplicates, "Only Check Indexable Pages for Duplicates");
                cb(ui, &mut c.near_duplicates, "Enable Near Duplicates");
                ui.add_enabled(c.near_duplicates, egui::Slider::new(&mut c.near_threshold, 50..=99).text("Near Duplicate Similarity Threshold (%)"));
            }
            8 => { ui.label("Spell and grammar checking needs language dictionaries and is not available in Tadpole Spider 1.0."); }
            9 => {
                ui.horizontal(|ui| {
                    ui.radio_value(&mut c.robots_mode, 0, "Respect robots.txt");
                    ui.radio_value(&mut c.robots_mode, 1, "Ignore robots.txt");
                    ui.radio_value(&mut c.robots_mode, 2, "Ignore robots.txt but report status");
                });
                cb(ui, &mut c.show_internal_blocked, "Show Internal URLs Blocked by robots.txt");
                cb(ui, &mut c.show_external_blocked, "Show External URLs Blocked by robots.txt");
                ui.label("Custom robots.txt (used instead of the live file when not empty):");
                text(ui, &mut c.custom_robots, 8);
            }
            10 => {
                cb(ui, &mut c.remove_all_params, "Remove all parameters");
                cb(ui, &mut c.lowercase_urls, "Lowercase all URLs");
                ui.label("Remove these parameters (one per line):");
                text(ui, &mut c.remove_params, 3);
                ui.label("Regex replace (one per line, pattern => replacement):");
                text(ui, &mut c.regex_replace, 4);
                ui.horizontal(|ui| { ui.label("Test:"); ui.text_edit_singleline(&mut self.test_url); });
                if !self.test_url.is_empty() { ui.label(format!("Becomes: {}", crate::crawler::preview_rewrite(&self.cfg, &self.test_url))); }
            }
            11 => { ui.label("Hosts treated as part of the site (one per line), e.g. a CDN serving your images:"); text(ui, &mut c.cdns, 5); }
            12 | 13 => {
                let inc = self.settings_page == 12;
                ui.label(if inc { "Only crawl URLs matching these regular expressions (one per line; empty = everything):" } else { "Do not crawl URLs matching these regular expressions (one per line):" });
                text(ui, if inc { &mut c.include } else { &mut c.exclude }, 8);
                ui.horizontal(|ui| { ui.label("Test URL:"); ui.text_edit_singleline(&mut self.test_url); });
                if !self.test_url.is_empty() { ui.label(crate::crawler::url_filter_verdict(&self.cfg, &self.test_url)); }
            }
            14 => {
                num(ui, "Max Threads", &mut c.threads);
                ui.horizontal(|ui| { ui.checkbox(&mut c.limit_rate, "Limit URL/s"); ui.add_enabled(c.limit_rate, egui::DragValue::new(&mut c.max_rate).speed(0.1)); ui.label("Max URL/s"); });
            }
            15 => {
                egui::ComboBox::from_label("Preset User-Agents").selected_text("Choose preset").show_ui(ui, |ui| {
                    for (n, ua, rb) in [("Tadpole Spider", "Tadpole Spider/1.0", "Tadpole Spider"), ("Googlebot (desktop)", "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)", "Googlebot"),
                        ("Googlebot (smartphone)", "Mozilla/5.0 (Linux; Android 6.0.1; Nexus 5X Build/MMB29P) AppleWebKit/537.36 (KHTML, like Gecko) Mobile Safari/537.36 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)", "Googlebot"),
                        ("Bingbot", "Mozilla/5.0 (compatible; bingbot/2.0; +http://www.bing.com/bingbot.htm)", "bingbot"),
                        ("Chrome", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36", "Tadpole Spider")] {
                        if ui.selectable_label(false, n).clicked() { c.user_agent = ua.into(); c.robots_user_agent = rb.into(); }
                    }
                });
                ui.label("HTTP Request User-Agent");
                ui.add(egui::TextEdit::singleline(&mut c.user_agent).desired_width(f32::INFINITY));
                ui.label("Robots User-Agent");
                ui.add(egui::TextEdit::singleline(&mut c.robots_user_agent).desired_width(f32::INFINITY));
            }
            16 => { ui.label("Custom HTTP headers sent with every request (one per line, Name: value). Accept-Language is a common one."); text(ui, &mut c.custom_headers, 8); }
            17 => {
                let mut gone = None;
                for (i, s) in c.searches.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.name).hint_text("Name").desired_width(110.0));
                        ui.add(egui::TextEdit::singleline(&mut s.pattern).hint_text("Regex").desired_width(240.0));
                        egui::ComboBox::from_id_salt(("cs", i)).selected_text(if s.contains { "Contains" } else { "Does not contain" }).show_ui(ui, |ui| { ui.selectable_value(&mut s.contains, true, "Contains"); ui.selectable_value(&mut s.contains, false, "Does not contain"); });
                        if ui.button("x").clicked() { gone = Some(i); }
                    });
                }
                if let Some(i) = gone { c.searches.remove(i); }
                ui.horizontal_wrapped(|ui| {
                    ui.label("Recipes:");
                    for (n, re, contains) in crate::tips::CUSTOM_SEARCH_RECIPES {
                        if ui.small_button(n).clicked() { c.searches.push(CustomSearch { name: n.into(), pattern: re.into(), contains }); }
                    }
                });
                if ui.button("+ Add search").clicked() { c.searches.push(CustomSearch { name: format!("Search {}", c.searches.len() + 1), pattern: String::new(), contains: true }); }
            }
            18 => {
                let mut gone = None;
                for (i, s) in c.extractions.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.name).hint_text("Name").desired_width(110.0));
                        egui::ComboBox::from_id_salt(("ce", i)).selected_text(if s.css { "CSSPath" } else { "Regex" }).show_ui(ui, |ui| { ui.selectable_value(&mut s.css, true, "CSSPath"); ui.selectable_value(&mut s.css, false, "Regex"); });
                        ui.add(egui::TextEdit::singleline(&mut s.expr).hint_text(if s.css { "e.g. h1, .price" } else { "e.g. SKU: (\\w+)" }).desired_width(240.0));
                        if ui.button("x").clicked() { gone = Some(i); }
                    });
                }
                if let Some(i) = gone { c.extractions.remove(i); }
                ui.horizontal_wrapped(|ui| {
                    ui.label("Recipes:");
                    for (n, css, expr) in crate::tips::EXTRACT_RECIPES {
                        if ui.small_button(n).clicked() { c.extractions.push(CustomExtract { name: n.into(), css, expr: expr.into() }); }
                    }
                });
                if ui.button("+ Add extractor").clicked() { c.extractions.push(CustomExtract { name: format!("Extractor {}", c.extractions.len() + 1), css: true, expr: String::new() }); }
            }
            19 => {
                ui.label("These integrations need online accounts and API keys and are not available in Tadpole Spider 1.0:");
                for n in ["Google Analytics 4", "Google Search Console", "GSC URL Inspection", "PageSpeed Insights", "Majestic", "Ahrefs", "Moz"] { ui.add_enabled(false, egui::Checkbox::new(&mut false, n)); }
            }
            20 => {
                ui.label("Basic authentication sent with every request:");
                ui.horizontal(|ui| { ui.label("Username"); ui.text_edit_singleline(&mut c.auth_user); });
                ui.horizontal(|ui| { ui.label("Password"); ui.add(egui::TextEdit::singleline(&mut c.auth_pass).password(true)); });
            }
            _ => {
                ui.label("Memory Allocation: managed automatically.   Storage Mode: memory.   Language: English.");
                ui.separator();
                ui.label("Proxy (e.g. http://host:3128, leave empty for none):");
                ui.text_edit_singleline(&mut c.proxy);
            }
        }
    }
}
