use crate::checks::*;
use crate::crawler::Page;
use crate::ui::App;
use std::collections::HashSet;

pub struct SitemapOpts {
    pub images: bool, // false = XML sitemap, true = images sitemap
    pub noindex: bool,
    pub canonicalised: bool,
    pub paginated: bool,
    pub pdf: bool,
    pub non200: bool,
    pub lastmod: bool,
    pub priority: bool,
    pub changefreq: usize,
}
pub const FREQS: [&str; 8] = ["(none)", "always", "hourly", "daily", "weekly", "monthly", "yearly", "never"];
impl SitemapOpts {
    pub fn new(images: bool) -> Self {
        Self { images, noindex: false, canonicalised: false, paginated: false, pdf: false, non200: false, lastmod: true, priority: true, changefreq: 0 }
    }
}

fn csv(rows: &[Vec<String>]) -> String {
    rows.iter().map(|r| r.iter().map(|c| format!("\"{}\"", c.replace('"', "\"\""))).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\n") + "\n"
}
fn s(x: &str) -> String {
    x.to_string()
}
fn xml(x: &str) -> String {
    x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

// "Tue, 15 Nov 1994 08:12:31 GMT" -> "1994-11-15"
fn http_date(d: &str) -> Option<String> {
    let p: Vec<&str> = d.split_whitespace().collect();
    let m = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|m| Some(m) == p.get(2))? + 1;
    Some(format!("{}-{:02}-{:02}", p.get(3)?, m, p.get(1)?.parse::<u32>().ok()?))
}

impl App {
    // Where to write: the self-test folder if set, no file for screenshot runs, otherwise ask the person.
    fn pick_save(&self, name: &str) -> Option<std::path::PathBuf> {
        if let Some(d) = &self.out_dir { return Some(d.join(name)); }
        if self.shot.is_some() { return None; }
        rfd::FileDialog::new().set_file_name(name).save_file()
    }

    pub fn save_text(&mut self, name: &str, content: String) {
        let Some(path) = self.pick_save(name) else { return };
        self.msg = match std::fs::write(&path, content) { Ok(_) => format!("Saved {}", path.display()), Err(e) => format!("Save failed: {e}") };
        self.msg_path = Some(path);
    }

    fn matching(&self, tab: &str, filter: &str) -> Vec<&Page> {
        self.pages.iter().filter(|p| matches(tab, filter, p, &self.ctx, &self.cfg.prefs)).collect()
    }

    fn status_of(&self, u: &str) -> String {
        self.ctx.status.get(u).map(|c| if *c == 0 { s("") } else { c.to_string() }).unwrap_or_default()
    }

    // ----- current view / issues -----
    pub fn export_view(&mut self) {
        if self.tab >= TABS.len() {
            return self.export_issues();
        }
        let cols = self.cols_for(self.tab);
        let mut rows = vec![cols.clone()];
        for i in self.visible() {
            rows.push(cols.iter().map(|c| cell(c, &self.pages[i], &self.ctx)).collect());
        }
        let name = format!("{}_{}.csv", TABS[self.tab].name.to_lowercase().replace(' ', "_"), TABS[self.tab].filters[self.filter].to_lowercase().replace(' ', "_"));
        self.save_text(&name, csv(&rows));
    }

    pub fn export_issues(&mut self) {
        let mut rows = vec![vec![s("Issue Name"), s("Issue Type"), s("Issue Priority"), s("URLs"), s("% of Total"), s("Description"), s("How To Fix")]];
        let total = self.pages.len().max(1);
        for (i, n) in &self.issue_rows {
            let x = &ISSUES[*i];
            rows.push(vec![format!("{}: {}", x.tab, x.filter), s(KINDS[x.kind as usize]), s(PRIOS[x.prio as usize]), n.to_string(), format!("{:.2}", *n as f64 * 100.0 / total as f64), s(x.desc), s(x.fix)]);
        }
        self.save_text("issues_overview.csv", csv(&rows));
    }

    // ----- bulk export -----
    pub fn export_filter(&mut self, tab: &str, filter: &str) {
        let ti = tab_index(tab);
        let cols = self.cols_for(ti);
        let mut rows = vec![cols.clone()];
        for p in self.matching(tab, filter) {
            rows.push(cols.iter().map(|c| cell(c, p, &self.ctx)).collect());
        }
        self.save_text(&format!("{}_{}.csv", tab.to_lowercase().replace(' ', "_"), filter.to_lowercase().replace(' ', "_")), csv(&rows));
    }

    pub fn export_filter_inlinks(&mut self, tab: &str, filter: &str) {
        let urls: HashSet<String> = self.matching(tab, filter).iter().map(|p| p.url.clone()).collect();
        let mut rows = vec![vec![s("Type"), s("Source"), s("Destination"), s("Anchor"), s("Link Position"), s("Follow"), s("Destination Status Code")]];
        for p in &self.pages {
            for l in p.link_info.iter().filter(|l| urls.contains(&l.target)) {
                rows.push(vec![l.kind.clone(), p.url.clone(), l.target.clone(), l.anchor.clone(), l.position.clone(), (!l.nofollow).to_string(), self.status_of(&l.target)]);
            }
        }
        self.save_text(&format!("{}_{}_inlinks.csv", tab.to_lowercase().replace(' ', "_"), filter.to_lowercase().replace(' ', "_")), csv(&rows));
    }

    // what: 0 all links, 1 anchor text (hyperlinks), 2 external links, 3 images
    pub fn export_links(&mut self, what: u8) {
        let mut rows = vec![vec![s("Type"), s("Source"), s("Destination"), s("Anchor"), s("Link Position"), s("Follow"), s("Destination Status Code")]];
        for p in &self.pages {
            for l in &p.link_info {
                let ext = url::Url::parse(&l.target).ok().and_then(|u| u.host_str().map(|h| root_domain(h) != root_domain(&self.ctx.host))).unwrap_or(false);
                let keep = match what { 0 => true, 1 => l.kind == "Hyperlink", 2 => ext, _ => l.kind == "Image" };
                if keep {
                    rows.push(vec![l.kind.clone(), p.url.clone(), l.target.clone(), l.anchor.clone(), l.position.clone(), (!l.nofollow).to_string(), self.status_of(&l.target)]);
                }
            }
        }
        let name = ["all_links", "all_anchor_text", "external_links", "all_image_inlinks"][what as usize];
        self.save_text(&format!("{name}.csv"), csv(&rows));
    }

    pub fn export_queued(&mut self) {
        let q: Vec<Vec<String>> = self.handle.as_ref().map(|h| h.lock().unwrap().queue.iter().map(|(u, d)| vec![u.clone(), d.to_string()]).collect()).unwrap_or_default();
        let mut rows = vec![vec![s("Queued URL"), s("Crawl Depth")]];
        rows.extend(q);
        self.save_text("queued_urls.csv", csv(&rows));
    }

    pub fn export_headers(&mut self) {
        let mut rows = vec![vec![s("Address"), s("Header"), s("Value")]];
        for p in &self.pages {
            for (k, v) in &p.headers { rows.push(vec![p.url.clone(), k.clone(), v.clone()]); }
        }
        self.save_text("all_http_response_headers.csv", csv(&rows));
    }

    pub fn export_all_issues(&mut self) {
        let dir = match &self.out_dir { Some(d) => d.clone(), None => { if self.shot.is_some() { return; } let Some(d) = rfd::FileDialog::new().pick_folder() else { return }; d } };
        let mut n = 0;
        for (i, _) in self.issue_rows.clone() {
            let x = &ISSUES[i];
            let ti = tab_index(x.tab);
            let cols = self.cols_for(ti);
            let mut rows = vec![cols.clone()];
            for p in self.matching(x.tab, x.filter) { rows.push(cols.iter().map(|c| cell(c, p, &self.ctx)).collect()); }
            let name = format!("{}_{}.csv", x.tab.to_lowercase().replace(' ', "_"), x.filter.to_lowercase().replace([' ', '(', ')'], "_"));
            if std::fs::write(dir.join(name), csv(&rows)).is_ok() { n += 1; }
        }
        self.msg = format!("Saved {n} issue files to {}", dir.display());
        self.msg_path = Some(dir.join("x"));
    }

    // ----- reports -----
    pub fn report_overview(&mut self) {
        let mut rows = vec![vec![s("Section"), s("Item"), s("URLs")]];
        rows.push(vec![s("Summary"), s("Total URLs encountered"), self.pages.len().to_string()]);
        rows.push(vec![s("Summary"), s("Internal"), self.pages.iter().filter(|p| p.internal).count().to_string()]);
        rows.push(vec![s("Summary"), s("External"), self.pages.iter().filter(|p| !p.internal).count().to_string()]);
        for (ti, t) in TABS.iter().enumerate() {
            for (fi, f) in t.filters.iter().enumerate() {
                rows.push(vec![s(t.name), s(f), self.counts.get(&(ti, fi)).copied().unwrap_or(0).to_string()]);
            }
        }
        self.save_text("crawl_overview.csv", csv(&rows));
    }

    fn chain(&self, start: &str, with_canonical: bool) -> (Vec<String>, bool) {
        let mut hops = vec![start.to_string()];
        let mut cur = start.to_string();
        loop {
            let next = self.ctx.redirects.get(&cur).cloned().or_else(|| {
                if !with_canonical { return None; }
                let p = self.pages.iter().find(|p| p.url == cur)?;
                let c = p.canonical.first()?;
                let abs = url::Url::parse(&cur).ok()?.join(c).ok().map(|u| crate::crawler::normalize(&u))?;
                (abs != cur).then_some(abs)
            });
            let Some(n) = next else { return (hops, false) };
            if hops.contains(&n) { hops.push(n); return (hops, true); }
            hops.push(n.clone());
            cur = n;
            if hops.len() > self.cfg.max_redirects.max(1) + 1 { return (hops, false); }
        }
    }

    pub fn report_redirects(&mut self, chains_only: bool, with_canonical: bool) {
        let mut rows = vec![vec![s("Address"), s("Status Code"), s("Number of Redirects"), s("Loop"), s("Final Address"), s("Final Status Code"), s("Hops")]];
        let starts: Vec<String> = self.pages.iter().filter(|p| (300..400).contains(&p.status_code) || (with_canonical && !p.canonical.is_empty())).map(|p| p.url.clone()).collect();
        for u in starts {
            let (h, lp) = self.chain(&u, with_canonical);
            let n = h.len() - 1;
            if n == 0 || (chains_only && n < 2 && !lp) { continue; }
            let last = h.last().cloned().unwrap_or_default();
            rows.push(vec![u.clone(), self.status_of(&u), n.to_string(), lp.to_string(), last.clone(), self.status_of(&last), h.join(" > ")]);
        }
        let name = match (chains_only, with_canonical) { (false, _) => "all_redirects.csv", (true, false) => "redirect_chains.csv", _ => "redirect_and_canonical_chains.csv" };
        self.save_text(name, csv(&rows));
    }

    pub fn report_canonicals(&mut self, non_indexable: bool) {
        let mut rows = vec![vec![s("Address"), s("Canonical Link Element"), s("Canonical Status Code"), s("Canonical Indexability")]];
        for p in self.pages.iter().filter(|p| is_html_ok(p)) {
            let Some(c) = p.canonical.first().and_then(|c| url::Url::parse(&p.url).ok()?.join(c).ok()).map(|u| crate::crawler::normalize(&u)) else { continue };
            let tgt = self.pages.iter().find(|q| q.url == c);
            let idx = tgt.map(|q| q.indexability.clone()).unwrap_or_else(|| s("Unknown"));
            if non_indexable {
                if tgt.is_none() || idx == "Indexable" { continue; }
            } else if c == p.url { continue; }
            rows.push(vec![p.url.clone(), c.clone(), self.status_of(&c), idx]);
        }
        self.save_text(if non_indexable { "non_indexable_canonicals.csv" } else { "canonical_chains.csv" }, csv(&rows));
    }

    // kind: 0 all, 1 missing return, 2 non-200, 3 unlinked
    pub fn report_hreflang(&mut self, kind: u8) {
        let linked: HashSet<&str> = self.pages.iter().flat_map(|p| p.link_info.iter().filter(|l| l.kind == "Hyperlink").map(|l| l.target.as_str())).collect();
        let mut rows = vec![vec![s("Address"), s("hreflang"), s("Alternate URL"), s("Alternate Status Code")]];
        for p in self.pages.iter().filter(|p| is_html_ok(p)) {
            for (lang, u) in &p.hreflang {
                let st = self.ctx.status.get(u).copied().unwrap_or(0);
                let keep = match kind {
                    0 => true,
                    1 => u != &p.url && self.ctx.hreflangs.get(u).map(|b| !b.contains(&p.url)).unwrap_or(false),
                    2 => st != 0 && st != 200,
                    _ => !linked.contains(u.as_str()),
                };
                if keep { rows.push(vec![p.url.clone(), lang.clone(), u.clone(), self.status_of(u)]); }
            }
        }
        self.save_text(["all_hreflang_urls.csv", "hreflang_missing_return_links.csv", "hreflang_non_200.csv", "hreflang_unlinked.csv"][kind as usize], csv(&rows));
    }

    pub fn report_pagination(&mut self, unlinked: bool) {
        let mut rows = vec![vec![s("Address"), s("rel"), s("Pagination URL"), s("Status Code")]];
        for p in self.pages.iter().filter(|p| is_html_ok(p)) {
            for (rel, u) in [("next", &p.rel_next), ("prev", &p.rel_prev)] {
                if u.is_empty() { continue; }
                let st = self.ctx.status.get(u).copied().unwrap_or(0);
                if (unlinked && !p.links.contains(u)) || (!unlinked && st != 0 && st != 200) {
                    rows.push(vec![p.url.clone(), s(rel), u.clone(), self.status_of(u)]);
                }
            }
        }
        self.save_text(if unlinked { "unlinked_pagination_urls.csv" } else { "non_200_pagination_urls.csv" }, csv(&rows));
    }

    pub fn report_insecure(&mut self) {
        let mut rows = vec![vec![s("Address"), s("Issue")]];
        for p in self.pages.iter().filter(|p| p.internal && p.status_code > 0) {
            if p.url.starts_with("http://") { rows.push(vec![p.url.clone(), s("HTTP URL")]); }
            if p.mixed_content { rows.push(vec![p.url.clone(), s("Mixed content")]); }
            if p.form_on_http { rows.push(vec![p.url.clone(), s("Form on HTTP URL")]); }
        }
        self.save_text("insecure_content.csv", csv(&rows));
    }

    pub fn report_serp(&mut self) {
        let l = self.cfg.prefs.clone();
        let mut rows = vec![vec![s("Address"), s("Title"), s("Title Length"), s("Title Pixel Width"), s("Title Status"), s("Meta Description"), s("Description Length"), s("Description Pixel Width"), s("Description Status")]];
        for p in self.pages.iter().filter(|p| is_html_ok(p)) {
            let ts = if p.title.is_empty() { "Missing" } else if p.title.chars().count() > l.title_chars || px(&p.title) > l.title_px { "Too long" } else if p.title.chars().count() < l.title_min_chars { "Too short" } else { "OK" };
            let ds = if p.desc.is_empty() { "Missing" } else if p.desc.chars().count() > l.desc_chars || px(&p.desc) > l.desc_px { "Too long" } else if p.desc.chars().count() < l.desc_min_chars { "Too short" } else { "OK" };
            rows.push(vec![p.url.clone(), p.title.clone(), p.title.chars().count().to_string(), (px(&p.title) as usize).to_string(), s(ts), p.desc.clone(), p.desc.chars().count().to_string(), (px(&p.desc) as usize).to_string(), s(ds)]);
        }
        self.save_text("serp_summary.csv", csv(&rows));
    }

    pub fn report_structured_data(&mut self) {
        let mut rows = vec![vec![s("Address"), s("Structured Data Items")]];
        for p in self.pages.iter().filter(|p| is_html_ok(p) && p.sd_count > 0) { rows.push(vec![p.url.clone(), p.sd_count.to_string()]); }
        self.save_text("structured_data_summary.csv", csv(&rows));
    }

    pub fn report_header_summary(&mut self) {
        let mut m: std::collections::BTreeMap<String, usize> = Default::default();
        for p in &self.pages { for (k, _) in &p.headers { *m.entry(k.to_lowercase()).or_insert(0) += 1; } }
        let mut rows = vec![vec![s("Header"), s("URLs")]];
        rows.extend(m.into_iter().map(|(k, v)| vec![k, v.to_string()]));
        self.save_text("http_header_summary.csv", csv(&rows));
    }

    // Prioritised Markdown checklist: biggest impact first, with example URLs.
    pub fn export_action_plan(&mut self) {
        let total = self.pages.len().max(1);
        let mut rows = self.issue_rows.clone();
        rows.sort_by(|a, b| impact(b.0, b.1, total).partial_cmp(&impact(a.0, a.1, total)).unwrap_or(std::cmp::Ordering::Equal));
        let mut md = format!("# SEO action plan for {}\n\nSEO health: **{:.0}/100 (grade {})** across {} URLs. Fix from the top: the list is ordered by impact.\n\n", self.host, self.health, grade(self.health), self.pages.len());
        for (n, (i, count)) in rows.iter().take(25).enumerate() {
            let x = &ISSUES[*i];
            md += &format!("## {}. [{} / {}] {}: {} ({} URLs)\n\n- [ ] {}\n- Why it matters: {}\n", n + 1, KINDS[x.kind as usize], PRIOS[x.prio as usize], x.tab, x.filter, count, x.fix, x.desc);
            for p in self.matching(x.tab, x.filter).iter().take(5) { md += &format!("  - {}\n", p.url); }
            md += "\n";
        }
        if rows.is_empty() { md += "No issues found. Nice work.\n"; }
        self.save_text("seo_action_plan.md", md);
    }

    // ----- sitemaps -----
    pub fn make_sitemap(&mut self, o: &SitemapOpts) {
        let pick: Vec<&Page> = self.pages.iter().filter(|p| {
            p.internal && (p.kind == "HTML" || (o.pdf && p.kind == "PDF"))
                && (o.non200 || p.status_code == 200)
                && (o.noindex || !p.robots.contains("noindex"))
                && (o.canonicalised || p.indexability_status != "Canonicalised")
                && (o.paginated || (p.rel_next.is_empty() && p.rel_prev.is_empty()))
                && !p.blocked
        }).collect();
        let mut entries: Vec<String> = vec![];
        for p in &pick {
            let mut e = format!("  <url>\n    <loc>{}</loc>\n", xml(&p.url));
            if o.lastmod { if let Some(d) = http_date(&p.last_modified) { e += &format!("    <lastmod>{d}</lastmod>\n"); } }
            if o.changefreq > 0 { e += &format!("    <changefreq>{}</changefreq>\n", FREQS[o.changefreq]); }
            if o.priority { e += &format!("    <priority>{:.1}</priority>\n", [1.0f32, 0.8, 0.6, 0.4][(p.depth as usize).min(3)]); }
            if o.images {
                let mut seen = HashSet::new();
                for (u, _) in p.img_alts.iter().take(1000) {
                    if seen.insert(u) && self.ctx.status.get(u).copied().unwrap_or(0) == 200 { e += &format!("    <image:image><image:loc>{}</image:loc></image:image>\n", xml(u)); }
                }
                if !e.contains("<image:image>") { continue; }
            }
            e += "  </url>\n";
            entries.push(e);
        }
        let ns = if o.images { "xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\"" } else { "xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"" };
        let base = if o.images { "images_sitemap" } else { "sitemap" };
        let n = entries.len();
        if n == 0 { self.msg = "No URLs matched the sitemap options".into(); return; }
        let Some(path) = self.pick_save(&format!("{base}.xml")) else { return };
        let chunks: Vec<&[String]> = entries.chunks(50_000).collect();
        let mut written = vec![];
        for (i, c) in chunks.iter().enumerate() {
            let p = if chunks.len() == 1 { path.clone() } else { path.with_file_name(format!("{base}_{}.xml", i + 1)) };
            let body = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset {ns}>\n{}</urlset>\n", c.concat());
            if std::fs::write(&p, body).is_ok() { written.push(p); }
        }
        if chunks.len() > 1 {
            let idx: String = written.iter().filter_map(|p| p.file_name()).map(|f| format!("  <sitemap><loc>{}</loc></sitemap>\n", f.to_string_lossy())).collect();
            let _ = std::fs::write(path.with_file_name(format!("{base}_index.xml")), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{idx}</sitemapindex>\n"));
        }
        self.msg = format!("Saved {} sitemap file(s) with {n} URLs", written.len());
        self.msg_path = Some(path);
    }
}

impl App {
    // Headless check used by `--selftest <folder>`: runs every export once and reports what was written.
    pub fn run_selftest(&mut self) {
        self.selftest = false;
        for (t, f) in [("Page Titles", "Missing"), ("Links", "Links To Broken URLs")] { self.export_filter(t, f); }
        self.export_filter_inlinks("Response Codes", "Client Error (4xx)");
        self.export_view();
        self.export_issues();
        self.export_all_issues();
        self.export_action_plan();
        self.report_overview();
        for (c, w) in [(false, false), (true, false), (true, true)] { self.report_redirects(c, w); }
        self.report_canonicals(false);
        self.report_canonicals(true);
        for k in 0..4 { self.report_hreflang(k); }
        self.report_pagination(false);
        self.report_pagination(true);
        self.report_insecure();
        self.report_serp();
        self.report_structured_data();
        self.report_header_summary();
        for k in 0..4 { self.export_links(k); }
        self.export_queued();
        self.export_headers();
        self.make_sitemap(&SitemapOpts::new(false));
        self.make_sitemap(&SitemapOpts::new(true));
        self.save_crawl(true);
        let saved = self.out_dir.clone().unwrap().join("selftest.tadpole");
        let n = self.pages.len();
        self.open_path(&saved.to_string_lossy());
        let reopened = self.pages.len();
        self.compare_path(saved);
        let diffs = self.compare.as_ref().map(|c| c.rows.len()).unwrap_or(999);
        let mut bad = vec![];
        for k in 0..6 {
            self.open_vis(k);
            let ok = self.vis.is_some();
            if !ok { bad.push(format!("visualisation {k}")); }
        }
        let mut files: Vec<(String, u64)> = std::fs::read_dir(self.out_dir.as_ref().unwrap()).map(|d| d.filter_map(|e| e.ok()).map(|e| (e.file_name().to_string_lossy().to_string(), e.metadata().map(|m| m.len()).unwrap_or(0))).collect()).unwrap_or_default();
        files.sort();
        for (f, sz) in &files { println!("  {f} ({sz} bytes)"); if *sz == 0 { bad.push(format!("empty file {f}")); } }
        if reopened != n { bad.push(format!("reopen changed page count {n} -> {reopened}")); }
        if diffs != 0 { bad.push(format!("compare with itself found {diffs} differences")); }
        println!("SELFTEST pages={n} issues={} health={:.0} files={} problems={}", self.issue_rows.len(), self.health, files.len(), bad.len());
        for b in &bad { println!("  PROBLEM: {b}"); }
        std::process::exit(if bad.is_empty() { 0 } else { 1 });
    }
}
