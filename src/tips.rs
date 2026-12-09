use crate::checks::tab_index;
use crate::ui::{App, Mode, GREEN, GREY};
use eframe::egui::{self, RichText};

#[derive(Clone, Copy)]
pub enum Act {
    None,
    Settings(usize),
    Tab(&'static str, &'static str),
    Mode(Mode),
    Issues,
    Vis(usize),
}

pub struct Lesson {
    pub cat: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub act: Act,
    pub label: &'static str,
}

const fn l(cat: &'static str, title: &'static str, body: &'static str, act: Act, label: &'static str) -> Lesson {
    Lesson { cat, title, body, act, label }
}

pub const CATS: [&str; 7] = ["Start here", "Crawl smarter", "Read the results", "Fix workflow", "Advanced recipes", "Reporting & sharing", "Shortcuts"];

pub const LESSONS: &[Lesson] = &[
    l("Start here", "Your first crawl in 60 seconds",
      "1. Type your site's address (https://example.com) in the toolbar and press Start.\n2. Watch the progress bar at the bottom. The right panel switches to Issues when the crawl finishes.\n3. Look at the SEO health score first, then work down the list from the top: it is sorted by impact (how serious the issue is x how many pages it hits).\n4. Double-click an issue to list the affected URLs, then click a URL to see its details below.",
      Act::None, ""),
    l("Start here", "Spider, List and SERP modes",
      "Spider follows links from a start URL: use it for audits.\nList checks only the URLs you paste or upload (a .txt or .csv): use it for redirect maps, migrations and checking a sample of pages. Links on those pages are not followed.\nSERP takes a CSV of url,title,description and measures lengths and pixel widths without crawling: use it to draft titles before publishing.",
      Act::Mode(Mode::List), "Switch to List mode"),
    l("Start here", "The screen at a glance",
      "Top tabs: one per kind of check (Internal, Response Codes, Page Titles...). Each has a filter drop-down; the number in brackets is how many URLs match.\nRight panel: Overview (all filters with counts), Issues (what to fix) and Site Structure (depth and status charts).\nBottom panel: details for the selected URL: inlinks, outlinks, images, a search-result preview and HTTP headers.\nThe Columns button hides columns you do not need; click a header to sort.",
      Act::None, ""),
    l("Crawl smarter", "Start small, then widen",
      "On a big site, do a first crawl with Limit Crawl Total at 500 and Limit Crawl Depth at 3. In a few minutes you see the template-level problems that repeat across thousands of pages. Raise the limits only when you need the full picture.",
      Act::Settings(2), "Open Limits"),
    l("Crawl smarter", "Audit just one section",
      "Start the crawl from a folder URL such as https://example.com/blog/ . Because 'Crawl Outside of Start Folder' is off, the spider stays inside /blog/ and only checks links that leave it. Turn that option on if you want the whole site from a deep start page.",
      Act::Settings(0), "Open Spider > Crawl"),
    l("Crawl smarter", "Include and Exclude with the Test box",
      "Exclude patterns are regular expressions, one per line. Useful ones:\n  \\?sessionid=      session URLs\n  /search/          internal search pages\n  \\.(zip|mp4)$      big downloads\nUse the Test URL box under the list to check what a pattern does before you crawl. Include works the other way round: only matching URLs are crawled.",
      Act::Settings(13), "Open Exclude"),
    l("Crawl smarter", "Be gentle with fragile servers",
      "Lower Max Threads (try 2) and tick Limit URL/s (try 1-2 per second) for small hosts. Raise '5xx Response Retries' to 2 so a brief server hiccup does not show up as an error. If the site slows down or starts returning 503s, stop the crawl and slow it further.",
      Act::Settings(14), "Open Speed"),
    l("Crawl smarter", "See the site the way Google does",
      "Pick the Googlebot (smartphone) preset under User-Agent: some sites serve different content or block unknown bots. Set robots.txt to 'Ignore robots.txt but report status' to crawl everything while still seeing which URLs are blocked.",
      Act::Settings(15), "Open User-Agent"),
    l("Crawl smarter", "Crawl a staging or password-protected site",
      "Enter the username and password under Authentication (sent as Basic auth). Add any extra header the staging server needs under HTTP Header. Staging sites usually block bots in robots.txt: switch robots handling to Ignore for that crawl.",
      Act::Settings(20), "Open Authentication"),
    l("Crawl smarter", "Find orphan pages",
      "Orphans are pages that exist (often in the sitemap) but have no internal links. Turn on 'Crawl Linked XML Sitemaps', crawl, then open Sitemaps > Orphan URLs. Also check Links > No Internal Inlinks.",
      Act::Settings(0), "Open Spider > Crawl"),
    l("Read the results", "How the SEO health score works",
      "Every issue subtracts points: Issues cost the most, then Warnings, then Opportunities, and High priority costs more than Low. The penalty grows with the share of pages affected (square-root scaled so one bad page does not wreck a big site). 90+ is A, 80+ B, 65+ C, 50+ D. Use it to track progress between crawls, not as an absolute truth.",
      Act::Issues, "Open Issues"),
    l("Read the results", "Triage: what to fix first",
      "1. Issues marked High: broken pages (4xx/5xx), redirect loops, missing titles, HTTP pages.\n2. Warnings with many URLs: duplicate titles, noindex pages you did not intend, redirect chains.\n3. Opportunities last: lengths, alt text, social tags.\nThe Issues list is already ordered this way; the 'Action plan' button saves it as a checklist.",
      Act::Issues, "Open Issues"),
    l("Read the results", "Response codes and what to do",
      "4xx: find who links to it (Bulk Export > Response Codes > Client Error (4xx) Inlinks lists each source page), then fix the link or redirect the old URL.\n3xx: fine for old URLs, but internal links should point at the final address (Links > Links To Redirects).\n5xx: retry later; if it persists it is a server problem to hand to developers.",
      Act::Tab("Response Codes", "Client Error (4xx)"), "Show 4xx URLs"),
    l("Read the results", "Indexability in one minute",
      "A page can be Non-Indexable because it is noindex, canonicalised to another URL, redirected, errored or blocked by robots.txt. Indexability Status says which. Pages you want in search must be Indexable with a 200 status. Check Directives > Noindex and Canonicals > Canonicalised for surprises.",
      Act::Tab("Directives", "Noindex"), "Show noindex pages"),
    l("Read the results", "Link Score, depth and weak pages",
      "Link Score (0-100) estimates internal authority from the link graph. Sort the Internal tab by Link Score: your important pages should be near the top. Pages deep in the site or with only one inlink (Links tab) are weak: link to them from stronger pages.",
      Act::Tab("Links", "Only One Internal Inlink"), "Show weakly linked pages"),
    l("Read the results", "Content quality checks",
      "Content tab: Exact Duplicates (identical text), Near Duplicates (turn on in Configuration > Duplicates), Low Content, Hard To Read (Flesch score under 40) and Keyword Stuffing (one word over 5% of the text). Content Area settings let you ignore navigation and footers when measuring.",
      Act::Tab("Content", "Exact Duplicates"), "Open Content"),
    l("Fix workflow", "The fix -> re-crawl -> compare loop",
      "1. Crawl and File > Save the result before changes.\n2. Fix a batch of issues.\n3. Crawl again, then Mode > Compare and choose the earlier file: you see new URLs, removed URLs and changed status codes, titles, descriptions, H1s and indexability.\nThe health score should rise; the comparison proves what changed.",
      Act::None, ""),
    l("Fix workflow", "Clean up redirect chains",
      "Reports > Redirects > Redirect Chains lists every chain with its hops. Fix by editing the first redirect to point at the final URL, and update internal links to that final URL (Links > Links To Redirects shows pages that need editing).",
      Act::Tab("Response Codes", "Redirect Chain"), "Show redirect chains"),
    l("Fix workflow", "Write better titles and descriptions",
      "Select a URL in Page Titles or Meta Description and open the SERP Snippet tab: it shows how the result will look and a bar for pixel width. Fix Missing and Duplicate first, then Over-length ones. Put the main keyword near the start and keep each description unique.",
      Act::Tab("Page Titles", "Duplicate"), "Show duplicate titles"),
    l("Advanced recipes", "Custom extraction: pull data from every page",
      "Configuration > Custom Extraction accepts a CSS selector (h1, .price, [itemprop=sku]) or a regex whose first group is captured. Use the recipe buttons for author, price, publish date and breadcrumbs. Results appear in the Custom Extraction tab and in exports.",
      Act::Settings(18), "Open Custom Extraction"),
    l("Advanced recipes", "Custom search: find or miss a snippet",
      "Custom Search counts regex matches in the raw HTML. 'Contains' flags pages that have it (for example 'out of stock' or leftover 'lorem ipsum'); 'Does not contain' flags pages that lack it (for example your analytics tag). The recipe buttons add common ones.",
      Act::Settings(17), "Open Custom Search"),
    l("Advanced recipes", "Stop duplicate URLs from tracking parameters",
      "Under URL Rewriting, add utm_source, utm_medium, utm_campaign, gclid and fbclid to 'Remove these parameters'. The crawler then treats /page?utm_source=x and /page as the same URL, so you do not drown in false duplicates. The Test box shows the result.",
      Act::Settings(10), "Open URL Rewriting"),
    l("Advanced recipes", "Audit hreflang",
      "Check Hreflang > Missing Return Links (every alternate must link back), Non-200 hreflang URLs and Missing Self Reference. Reports > Hreflang exports each list with the alternate URL and its status.",
      Act::Tab("Hreflang", "Missing Return Links"), "Open Hreflang"),
    l("Advanced recipes", "Use the visualisations",
      "Crawl Tree Graph shows how many clicks away pages are (long thin trees mean a deep site). Force-Directed diagrams show clusters of tightly linked pages and lonely nodes. The Inlink Anchor Text word cloud tells you what words your internal links use: if 'click here' dominates, improve your anchors.",
      Act::Vis(0), "Open Crawl Tree Graph"),
    l("Advanced recipes", "Social sharing check",
      "The Social tab finds pages missing Open Graph title, description and image, or a Twitter card. Without them, shared links look bare. Aim for a 1200x630 og:image on every shareable page.",
      Act::Tab("Social", "Missing Open Graph Image"), "Open Social"),
    l("Reporting & sharing", "Hand developers an action plan",
      "Reports > Action Plan (or the Action plan button in Issues) saves a Markdown checklist: the top issues by impact, how to fix each, and example URLs. Paste it into your tracker or send it as is.",
      Act::Issues, "Open Issues"),
    l("Reporting & sharing", "Exports for every need",
      "Export on any tab saves exactly what you see (visible columns, current filter and sort). Bulk Export gives link-level data such as every source of a broken URL. Reports gives ready-made summaries: crawl overview, redirects, canonicals, hreflang, insecure content, SERP summary.",
      Act::None, ""),
    l("Reporting & sharing", "Build a clean XML sitemap",
      "Sitemaps > XML Sitemap includes only indexable 200 pages by default: leave noindex, canonicalised, paginated and error URLs out. Lastmod comes from the Last-Modified header when the server sends it; priority follows crawl depth. Files over 50,000 URLs are split with an index file.",
      Act::None, ""),
    l("Reporting & sharing", "Keep a setup per client",
      "Set up the configuration once, then File > Configuration > Save As to keep it as a file per client, or Save Current Configuration as Default to use it for every new crawl.",
      Act::None, ""),
    l("Shortcuts", "Work faster",
      "Cmd/Ctrl+F: search URLs. Click a column header: sort (click again to reverse). Right-click a row: copy URL, open in browser, show inlinks or outlinks. Columns button: hide what you do not need. Double-click an issue: jump to its URLs. View > Reset Columns restores the defaults.",
      Act::None, ""),
];

pub const CUSTOM_SEARCH_RECIPES: [(&str, &str, bool); 3] = [
    ("Missing analytics tag", r"gtag\(|googletagmanager\.com|G-[A-Z0-9]{6,}", false),
    ("Out of stock", r"(?i)out of stock", true),
    ("Leftover lorem ipsum", r"(?i)lorem ipsum", true),
];
pub const EXTRACT_RECIPES: [(&str, bool, &str); 5] = [
    ("Author", true, "[rel=author], .author, [itemprop=author]"),
    ("Price", true, "[itemprop=price], .price"),
    ("Publish date", true, "time, [itemprop=datePublished]"),
    ("Breadcrumb", true, ".breadcrumb, nav[aria-label=breadcrumb]"),
    ("Analytics ID", false, r"(G-[A-Z0-9]{6,}|UA-\d+-\d+)"),
];

impl App {
    fn run_act(&mut self, a: Act) {
        match a {
            Act::None => {}
            Act::Settings(p) => self.open_settings(p),
            Act::Tab(t, f) => {
                let ti = tab_index(t);
                let fi = crate::checks::TABS[ti].filters.iter().position(|x| *x == f).unwrap_or(0);
                self.goto(ti, fi);
            }
            Act::Mode(m) => self.mode = m,
            Act::Issues => { self.show_right = true; self.right_tab = 1; }
            Act::Vis(k) => self.open_vis(k),
        }
    }

    pub fn show_tips(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut act = None;
        egui::Window::new("Tips & Tricks: use Tadpole Spider like a pro").open(&mut open).default_size([860.0, 560.0]).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.tip_search).hint_text("Search tips").desired_width(260.0));
                ui.weak(format!("{} lessons", LESSONS.len()));
            });
            ui.separator();
            let q = self.tip_search.to_lowercase();
            let visible: Vec<usize> = (0..LESSONS.len()).filter(|&i| q.is_empty() || LESSONS[i].title.to_lowercase().contains(&q) || LESSONS[i].body.to_lowercase().contains(&q)).collect();
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(270.0);
                    egui::ScrollArea::vertical().id_salt("tipnav").max_height(470.0).show(ui, |ui| {
                        for cat in CATS {
                            let items: Vec<usize> = visible.iter().copied().filter(|&i| LESSONS[i].cat == cat).collect();
                            if items.is_empty() { continue; }
                            ui.add_space(4.0);
                            ui.label(RichText::new(cat.to_uppercase()).small().color(GREY));
                            for i in items {
                                if ui.selectable_label(self.tip_sel == i, LESSONS[i].title).clicked() { self.tip_sel = i; }
                            }
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui| {
                    let l = &LESSONS[self.tip_sel.min(LESSONS.len() - 1)];
                    egui::ScrollArea::vertical().id_salt("tipbody").max_height(470.0).show(ui, |ui| {
                        ui.label(RichText::new(l.cat).small().color(GREY));
                        ui.label(RichText::new(l.title).size(20.0).strong().color(GREEN));
                        ui.add_space(6.0);
                        ui.label(RichText::new(l.body).size(14.0));
                        if !l.label.is_empty() {
                            ui.add_space(10.0);
                            if ui.add(egui::Button::new(RichText::new(l.label).color(egui::Color32::WHITE)).fill(GREEN)).clicked() { act = Some(l.act); }
                        }
                    });
                });
            });
        });
        if let Some(a) = act { self.run_act(a); }
        self.tips = open;
    }
}
