use crate::config::Config;
use crate::crawler::{normalize, Page};
use std::collections::{HashMap, HashSet};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Limits {
    pub title_chars: usize,
    pub title_min_chars: usize,
    pub title_px: f32,
    pub title_min_px: f32,
    pub desc_chars: usize,
    pub desc_min_chars: usize,
    pub desc_px: f32,
    pub desc_min_px: f32,
    pub url_chars: usize,
    pub h_chars: usize,
    pub alt_chars: usize,
    pub img_kb: usize,
    pub low_words: usize,
    pub high_ext_outlinks: usize,
    pub high_int_outlinks: usize,
    pub high_depth: u32,
    pub non_descriptive: String,
}
impl Default for Limits {
    // Values from SpiderFilterWatermarkConfig.<init> and seo.spider.serps.f (see MECHANICS.md).
    fn default() -> Self {
        Self { title_chars: 60, title_min_chars: 30, title_px: 561.0, title_min_px: 200.0, desc_chars: 155, desc_min_chars: 70, desc_px: 985.0, desc_min_px: 400.0, url_chars: 115, h_chars: 70, alt_chars: 100, img_kb: 100, low_words: 200, high_ext_outlinks: 10, high_int_outlinks: 1000, high_depth: 3, non_descriptive: "click here, click, more, read more, here, learn more, this page".into() }
    }
}
// shortcut: pixel width is an average-glyph estimate, not real font metrics.
pub const PX_PER_CHAR: f32 = 9.35;
pub fn px(s: &str) -> f32 {
    s.chars().count() as f32 * PX_PER_CHAR
}

pub struct Tab {
    pub name: &'static str,
    pub filters: &'static [&'static str],
    pub cols: &'static [&'static str],
}

const ALL_TYPES: &[&str] = &["All", "HTML", "JavaScript", "CSS", "Images", "PDF", "Other", "Unknown"];
pub const TABS: &[Tab] = &[
    Tab { name: "Internal", filters: ALL_TYPES,
        cols: &["Address", "Content Type", "Status Code", "Status", "Indexability", "Indexability Status", "Title 1", "Meta Description 1", "H1-1", "Word Count", "Size (bytes)", "Crawl Depth", "Link Score", "Inlinks", "Outlinks", "Response Time"] },
    Tab { name: "External", filters: ALL_TYPES, cols: &["Address", "Content Type", "Status Code", "Status", "Inlinks", "Response Time"] },
    Tab { name: "Security", filters: &["All", "HTTP URLs", "HTTPS URLs", "Mixed Content", "Form on HTTP URL", "Unsafe Cross-Origin Links", "Protocol-Relative Resource Links", "Missing HSTS Header", "Missing X-Content-Type-Options Header", "Missing X-Frame-Options Header", "Missing Content-Security-Policy Header", "Missing Secure Referrer-Policy Header"],
        cols: &["Address", "Status Code", "Content Type", "Indexability"] },
    Tab { name: "Response Codes", filters: &["All", "Blocked by Robots.txt", "No Response", "Success (2xx)", "Redirection (3xx)", "Redirect Chain", "Redirect Loop", "Client Error (4xx)", "Server Error (5xx)"],
        cols: &["Address", "Content Type", "Status Code", "Status", "Inlinks", "Response Time", "Redirect URI"] },
    Tab { name: "URL", filters: &["All", "Non ASCII Characters", "Underscores", "Uppercase", "Multiple Slashes", "Repetitive Path", "Contains Space", "Parameters", "Over 115 Characters"],
        cols: &["Address", "Content Type", "Status Code", "Status", "Indexability"] },
    Tab { name: "Page Titles", filters: &["All", "Missing", "Duplicate", "Over 60 Characters", "Below 30 Characters", "Over 561 Pixels", "Below 200 Pixels", "Same as H1"],
        cols: &["Address", "Title 1", "Title 1 Length", "Title 1 Pixel Width", "Indexability"] },
    Tab { name: "Meta Description", filters: &["All", "Missing", "Duplicate", "Over 155 Characters", "Below 70 Characters", "Over 985 Pixels", "Below 400 Pixels"],
        cols: &["Address", "Meta Description 1", "Meta Description 1 Length", "Meta Description 1 Pixel Width", "Indexability"] },
    Tab { name: "H1", filters: &["All", "Missing", "Duplicate", "Over 70 Characters", "Multiple"], cols: &["Address", "H1-1", "H1-1 Length", "H1-2", "Indexability"] },
    Tab { name: "H2", filters: &["All", "Missing", "Duplicate", "Over 70 Characters", "Multiple"], cols: &["Address", "H2-1", "H2-1 Length", "H2-2", "Indexability"] },
    Tab { name: "Images", filters: &["All", "Over 100 KB", "Missing Alt Text", "Missing Alt Attribute", "Alt Text Over 100 Characters"],
        cols: &["Address", "Content Type", "Size (bytes)", "Status Code", "Inlinks"] },
    Tab { name: "Canonicals", filters: &["All", "Contains Canonical", "Self Referencing", "Canonicalised", "Missing", "Multiple"],
        cols: &["Address", "Canonical Link Element 1", "Indexability", "Indexability Status"] },
    Tab { name: "Directives", filters: &["All", "Index", "Noindex", "Follow", "Nofollow", "NoArchive", "NoSnippet"], cols: &["Address", "Meta Robots 1", "Status Code", "Indexability"] },
    Tab { name: "Content", filters: &["All", "Exact Duplicates", "Near Duplicates", "Low Content", "Hard To Read", "Keyword Stuffing", "Title Words Not In H1"], cols: &["Address", "Word Count", "Flesch Reading Ease", "Text Ratio", "Indexability"] },
    Tab { name: "Links", filters: &["All", "High External Outlinks", "High Internal Outlinks", "Internal Outlinks With No Anchor Text", "Non-Descriptive Anchor Text In Internal Outlinks", "Internal Nofollow Outlinks", "High Crawl Depth", "Links To Broken URLs", "Links To Redirects", "Only One Internal Inlink", "No Internal Inlinks"], cols: &["Address", "Crawl Depth", "Inlinks", "Outlinks", "External Outlinks", "Link Score"] },
    Tab { name: "Hreflang", filters: &["All", "Contains hreflang", "Missing", "Non-200 hreflang URLs", "Missing Return Links", "Missing Self Reference", "Missing X-Default"],
        cols: &["Address", "hreflang 1", "hreflang 2", "hreflang 3", "HTML Lang"] },
    Tab { name: "Pagination", filters: &["All", "Contains Pagination", "Non-200 Pagination URLs", "Pagination URL Not In Anchor"], cols: &["Address", "rel=next", "rel=prev", "Status Code"] },
    Tab { name: "Structured Data", filters: &["All", "Contains Structured Data", "Missing", "Contains Product Schema", "Contains Article Schema", "Contains FAQ Schema"], cols: &["Address", "Schema Types", "Structured Data Items", "Status Code"] },
    Tab { name: "Social", filters: &["All", "Missing Open Graph Title", "Missing Open Graph Description", "Missing Open Graph Image", "Missing Twitter Card"], cols: &["Address", "OG Title", "OG Image", "Twitter Card"] },
    Tab { name: "Sitemaps", filters: &["All", "URLs in Sitemap", "URLs Not in Sitemap", "Orphan URLs", "Non-Indexable URLs in Sitemap"], cols: &["Address", "Status Code", "Indexability", "Inlinks"] },
    Tab { name: "AMP", filters: &["All", "Contains AMP Link"], cols: &["Address", "AMP URL", "Status Code"] },
    Tab { name: "Validation", filters: &["All", "Missing Viewport Meta", "Missing HTML Lang", "Skipped Heading Levels"], cols: &["Address", "HTML Lang", "Status Code"] },
    Tab { name: "Custom Search", filters: &["All", "Contains", "Does Not Contain"], cols: &["Address", "Status Code"] },
    Tab { name: "Custom Extraction", filters: &["All", "Has Extraction"], cols: &["Address", "Status Code"] },
];
pub fn tab_index(name: &str) -> usize {
    TABS.iter().position(|t| t.name == name).unwrap_or(0)
}

#[derive(Default)]
pub struct Ctx {
    pub titles: HashMap<String, usize>,
    pub descs: HashMap<String, usize>,
    pub h1s: HashMap<String, usize>,
    pub h2s: HashMap<String, usize>,
    pub hashes: HashMap<u64, usize>,
    pub inlinks: HashMap<String, usize>,
    pub img_flags: HashMap<String, (bool, bool, bool)>,
    pub status: HashMap<String, u16>,
    pub redirects: HashMap<String, String>,
    pub hreflangs: HashMap<String, Vec<String>>,
    pub sitemap: HashSet<String>,
    pub has_sitemap: bool,
    pub host: String,
    pub scores: HashMap<String, f32>,
    pub near_dups: HashSet<String>,
    pub search_names: Vec<String>,
    pub search_contains: Vec<bool>,
    pub extract_names: Vec<String>,
    pub ignore_non_idx: bool,
    pub ignore_paginated: bool,
    pub max_redirects: usize,
}

pub fn root_domain(h: &str) -> &str {
    h.strip_prefix("www.").unwrap_or(h)
}

pub fn build_ctx(pages: &[Page], inlinks: HashMap<String, usize>, sitemap: &[String], cfg: &Config, host: &str) -> Ctx {
    let l = &cfg.prefs;
    let mut c = Ctx {
        inlinks, sitemap: sitemap.iter().cloned().collect(), has_sitemap: !sitemap.is_empty(), host: host.to_string(),
        search_names: cfg.searches.iter().map(|s| s.name.clone()).collect(), search_contains: cfg.searches.iter().map(|s| s.contains).collect(),
        extract_names: cfg.extractions.iter().map(|s| s.name.clone()).collect(),
        ignore_non_idx: cfg.ignore_non_indexable_for_issues, ignore_paginated: cfg.ignore_paginated_for_duplicates, max_redirects: cfg.max_redirects,
        ..Default::default()
    };
    // Link Score: PageRank over internal HTML pages, scaled 0-100.
    {
        let idx: HashMap<&str, usize> = pages.iter().enumerate().filter(|(_, p)| p.internal && p.kind == "HTML").map(|(i, p)| (p.url.as_str(), i)).collect();
        let n = idx.len();
        if n > 0 {
            let mut score: HashMap<&str, f32> = idx.keys().map(|k| (*k, 1.0 / n as f32)).collect();
            for _ in 0..15 {
                let mut next: HashMap<&str, f32> = idx.keys().map(|k| (*k, 0.15 / n as f32)).collect();
                for p in pages.iter().filter(|p| idx.contains_key(p.url.as_str())) {
                    let outs: Vec<&str> = p.links.iter().map(|s| s.as_str()).filter(|u| idx.contains_key(u)).collect();
                    if outs.is_empty() { continue; }
                    let share = 0.85 * score[p.url.as_str()] / outs.len() as f32;
                    for o in outs { *next.get_mut(o).unwrap() += share; }
                }
                score = next;
            }
            let max = score.values().cloned().fold(0.0f32, f32::max).max(1e-9);
            c.scores = score.into_iter().map(|(k, v)| (k.to_string(), v / max * 100.0)).collect();
        }
    }
    if cfg.near_duplicates {
        let maxd = ((100 - cfg.near_threshold.min(100)) as f32 / 100.0 * 64.0).round() as u32;
        let cand: Vec<&Page> = pages.iter().filter(|p| is_html_ok(p) && p.words >= 20 && (!cfg.only_indexable_duplicates || p.indexability == "Indexable")).take(6000).collect();
        for (i, a) in cand.iter().enumerate() {
            if cand[i + 1..].iter().any(|b| a.text_hash != b.text_hash && (a.near_hash ^ b.near_hash).count_ones() <= maxd) {
                c.near_dups.insert(a.url.clone());
            }
            for b in &cand[i + 1..] {
                if a.text_hash != b.text_hash && (a.near_hash ^ b.near_hash).count_ones() <= maxd { c.near_dups.insert(b.url.clone()); }
            }
        }
    }
    for p in pages {
        c.status.insert(p.url.clone(), p.status_code);
        if !p.redirect_url.is_empty() {
            c.redirects.insert(p.url.clone(), p.redirect_url.clone());
        }
        c.hreflangs.insert(p.url.clone(), p.hreflang.iter().map(|h| h.1.clone()).collect());
    }
    for p in pages.iter().filter(|p| is_html_ok(p)) {
        for (m, v) in [(&mut c.titles, &p.title), (&mut c.descs, &p.desc)] {
            if !v.is_empty() {
                *m.entry(v.to_lowercase()).or_insert(0) += 1;
            }
        }
        if let Some(v) = p.h1.first() {
            *c.h1s.entry(v.to_lowercase()).or_insert(0) += 1;
        }
        if let Some(v) = p.h2.first() {
            *c.h2s.entry(v.to_lowercase()).or_insert(0) += 1;
        }
        if p.words > 0 {
            *c.hashes.entry(p.text_hash).or_insert(0) += 1;
        }
        for (u, n) in &p.img_alts {
            let e = c.img_flags.entry(u.clone()).or_insert((false, false, false));
            if *n == 0 {
                e.0 = true;
                if p.img_no_alt_attr > 0 {
                    e.1 = true;
                }
            }
            if *n > l.alt_chars {
                e.2 = true;
            }
        }
    }
    c
}

pub fn is_html_ok(p: &Page) -> bool {
    p.internal && p.kind == "HTML" && (200..300).contains(&p.status_code)
}

fn chain_len(c: &Ctx, start: &str) -> (usize, bool) {
    let (mut cur, mut n) = (start.to_string(), 0);
    while let Some(next) = c.redirects.get(&cur) {
        n += 1;
        if next == start {
            return (n, true);
        }
        if n > c.max_redirects.max(1) {
            return (n, false);
        }
        cur = next.clone();
    }
    (n, false)
}

pub fn matches(tab: &str, f: &str, p: &Page, c: &Ctx, l: &Limits) -> bool {
    if f != "All" && c.ignore_non_idx && p.indexability != "Indexable" && matches!(tab, "Page Titles" | "Meta Description" | "H1" | "H2" | "Content" | "Canonicals" | "Directives") {
        return false;
    }
    if c.ignore_paginated && (!p.rel_next.is_empty() || !p.rel_prev.is_empty()) && matches!(f, "Duplicate" | "Exact Duplicates" | "Near Duplicates") {
        return false;
    }
    matches_inner(tab, f, p, c, l)
}

fn matches_inner(tab: &str, f: &str, p: &Page, c: &Ctx, l: &Limits) -> bool {
    let dup = |m: &HashMap<String, usize>, k: &str| !k.is_empty() && m.get(&k.to_lowercase()).copied().unwrap_or(0) > 1;
    let first = |v: &Vec<String>| v.first().cloned().unwrap_or_default();
    let n_in = c.inlinks.get(&p.url).copied().unwrap_or(0);
    match tab {
        "Internal" | "External" => p.internal == (tab == "Internal") && (f == "All" || p.kind == f),
        "Response Codes" => match f {
            "All" => true,
            "Blocked by Robots.txt" => p.blocked,
            "No Response" => p.status_code == 0 && !p.blocked,
            "Success (2xx)" => (200..300).contains(&p.status_code),
            "Redirection (3xx)" => (300..400).contains(&p.status_code),
            "Redirect Chain" => (300..400).contains(&p.status_code) && { let (n, lp) = chain_len(c, &p.url); n > 1 && !lp },
            "Redirect Loop" => (300..400).contains(&p.status_code) && chain_len(c, &p.url).1,
            "Client Error (4xx)" => (400..500).contains(&p.status_code),
            _ => p.status_code >= 500,
        },
        "URL" => p.internal && match f {
            "All" => true,
            "Non ASCII Characters" => !p.url.is_ascii(),
            "Underscores" => p.url.contains('_'),
            "Uppercase" => p.url.split("://").nth(1).and_then(|r| r.split_once('/')).map(|x| x.1.chars().any(|ch| ch.is_uppercase())).unwrap_or(false),
            "Multiple Slashes" => p.url.split("://").nth(1).map(|r| r.contains("//")).unwrap_or(false),
            "Repetitive Path" => {
                let path = url::Url::parse(&p.url).map(|u| u.path().to_string()).unwrap_or_default();
                let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
                segs.windows(3).any(|w| w[0] == w[1] && w[1] == w[2])
            }
            "Contains Space" => p.url.contains("%20") || p.url.contains(' '),
            "Parameters" => p.url.contains('?'),
            _ => p.url.len() > l.url_chars,
        },
        "Page Titles" => is_html_ok(p) && match f {
            "All" => true,
            "Missing" => p.title.is_empty(),
            "Duplicate" => dup(&c.titles, &p.title),
            "Over 60 Characters" => p.title.chars().count() > l.title_chars,
            "Below 30 Characters" => !p.title.is_empty() && p.title.chars().count() < l.title_min_chars,
            "Over 561 Pixels" => px(&p.title) > l.title_px,
            "Below 200 Pixels" => !p.title.is_empty() && px(&p.title) < l.title_min_px,
            _ => !p.title.is_empty() && p.h1.first().map(|h| *h == p.title).unwrap_or(false),
        },
        "Meta Description" => is_html_ok(p) && match f {
            "All" => true,
            "Missing" => p.desc.is_empty(),
            "Duplicate" => dup(&c.descs, &p.desc),
            "Over 155 Characters" => p.desc.chars().count() > l.desc_chars,
            "Below 70 Characters" => !p.desc.is_empty() && p.desc.chars().count() < l.desc_min_chars,
            "Over 985 Pixels" => px(&p.desc) > l.desc_px,
            _ => !p.desc.is_empty() && px(&p.desc) < l.desc_min_px,
        },
        "H1" | "H2" => is_html_ok(p) && {
            let (v, m) = if tab == "H1" { (&p.h1, &c.h1s) } else { (&p.h2, &c.h2s) };
            match f {
                "All" => true,
                "Missing" => v.is_empty(),
                "Duplicate" => dup(m, &first(v)),
                "Over 70 Characters" => first(v).chars().count() > l.h_chars,
                _ => v.len() > 1,
            }
        },
        "Images" => p.internal && p.kind == "Images" && match f {
            "All" => true,
            "Over 100 KB" => p.size > l.img_kb * 1024,
            "Missing Alt Text" => c.img_flags.get(&p.url).map(|x| x.0).unwrap_or(false),
            "Missing Alt Attribute" => c.img_flags.get(&p.url).map(|x| x.1).unwrap_or(false),
            _ => c.img_flags.get(&p.url).map(|x| x.2).unwrap_or(false),
        },
        "Canonicals" => is_html_ok(p) && match f {
            "All" => true,
            "Contains Canonical" => !p.canonical.is_empty(),
            "Self Referencing" => p.canonical.first().map(|x| url::Url::parse(&p.url).ok().and_then(|b| b.join(x).ok()).map(|u| normalize(&u) == p.url).unwrap_or(false)).unwrap_or(false),
            "Canonicalised" => p.indexability_status == "Canonicalised",
            "Missing" => p.canonical.is_empty(),
            _ => p.canonical.len() > 1,
        },
        "Directives" => is_html_ok(p) && {
            let r = &p.robots;
            match f {
                "All" => true,
                "Index" => !r.contains("noindex"),
                "Noindex" => r.contains("noindex") || r.contains("none"),
                "Follow" => !r.contains("nofollow"),
                "Nofollow" => r.contains("nofollow"),
                "NoArchive" => r.contains("noarchive"),
                _ => r.contains("nosnippet"),
            }
        },
        "Security" => p.internal && p.status_code > 0 && match f {
            "All" => true,
            "HTTP URLs" => p.url.starts_with("http://"),
            "HTTPS URLs" => p.url.starts_with("https://"),
            "Mixed Content" => p.mixed_content,
            "Form on HTTP URL" => p.form_on_http,
            "Unsafe Cross-Origin Links" => p.unsafe_cross_origin,
            "Protocol-Relative Resource Links" => p.protocol_relative,
            "Missing HSTS Header" => p.url.starts_with("https") && !p.hsts,
            "Missing X-Content-Type-Options Header" => !p.xcto,
            "Missing X-Frame-Options Header" => p.kind == "HTML" && !p.xfo,
            "Missing Content-Security-Policy Header" => p.kind == "HTML" && !p.csp,
            _ => p.kind == "HTML" && !p.referrer,
        },
        "Content" => is_html_ok(p) && match f {
            "All" => true,
            "Exact Duplicates" => p.words > 0 && c.hashes.get(&p.text_hash).copied().unwrap_or(0) > 1,
            "Near Duplicates" => c.near_dups.contains(&p.url),
            "Hard To Read" => p.words >= 100 && p.flesch < 40.0,
            "Keyword Stuffing" => p.words >= 100 && p.top_words.first().map(|w| w.1 as f32 / p.words as f32 > 0.05).unwrap_or(false),
            "Title Words Not In H1" => {
                let h1 = p.h1.join(" ").to_lowercase();
                let words: Vec<String> = p.title.to_lowercase().split(|ch: char| !ch.is_alphanumeric()).filter(|w| w.chars().count() >= 4).map(String::from).collect();
                !h1.is_empty() && !words.is_empty() && !words.iter().any(|w| h1.contains(w.as_str()))
            }
            _ => p.words < l.low_words,
        },
        "Links" => is_html_ok(p) && {
            let is_ext = |u: &str| url::Url::parse(u).ok().and_then(|x| x.host_str().map(|h| root_domain(h) != root_domain(&c.host))).unwrap_or(false);
            let nd: Vec<String> = l.non_descriptive.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect();
            match f {
                "All" => true,
                "High External Outlinks" => p.link_info.iter().filter(|x| x.kind == "Hyperlink" && is_ext(&x.target)).count() > l.high_ext_outlinks,
                "High Internal Outlinks" => p.link_info.iter().filter(|x| x.kind == "Hyperlink" && !is_ext(&x.target)).count() > l.high_int_outlinks,
                "Internal Outlinks With No Anchor Text" => p.link_info.iter().any(|x| x.kind == "Hyperlink" && !is_ext(&x.target) && x.anchor.trim().is_empty()),
                "Non-Descriptive Anchor Text In Internal Outlinks" => p.link_info.iter().any(|x| x.kind == "Hyperlink" && !is_ext(&x.target) && nd.contains(&x.anchor.trim().to_lowercase())),
                "Internal Nofollow Outlinks" => p.link_info.iter().any(|x| x.kind == "Hyperlink" && x.nofollow && !is_ext(&x.target)),
                "Links To Broken URLs" => p.link_info.iter().any(|x| x.kind == "Hyperlink" && c.status.get(&x.target).map(|s| *s >= 400).unwrap_or(false)),
                "Links To Redirects" => p.link_info.iter().any(|x| x.kind == "Hyperlink" && c.status.get(&x.target).map(|s| (300..400).contains(s)).unwrap_or(false)),
                "Only One Internal Inlink" => p.depth > 0 && n_in == 1,
                "No Internal Inlinks" => p.depth > 0 && n_in == 0,
                _ => p.depth > l.high_depth,
            }
        },
        "Hreflang" => is_html_ok(p) && match f {
            "All" => true,
            "Contains hreflang" => !p.hreflang.is_empty(),
            "Missing" => p.hreflang.is_empty(),
            "Non-200 hreflang URLs" => p.hreflang.iter().any(|h| c.status.get(&h.1).map(|s| *s != 200).unwrap_or(false)),
            "Missing Return Links" => p.hreflang.iter().any(|h| h.1 != p.url && c.hreflangs.get(&h.1).map(|b| !b.contains(&p.url)).unwrap_or(false)),
            "Missing Self Reference" => !p.hreflang.is_empty() && !p.hreflang.iter().any(|h| h.1 == p.url),
            _ => !p.hreflang.is_empty() && !p.hreflang.iter().any(|h| h.0 == "x-default"),
        },
        "Pagination" => is_html_ok(p) && match f {
            "All" => true,
            "Contains Pagination" => !p.rel_next.is_empty() || !p.rel_prev.is_empty(),
            "Non-200 Pagination URLs" => [&p.rel_next, &p.rel_prev].iter().any(|u| !u.is_empty() && c.status.get(*u).map(|s| *s != 200).unwrap_or(false)),
            _ => [&p.rel_next, &p.rel_prev].iter().any(|u| !u.is_empty() && !p.links.contains(*u)),
        },
        "Structured Data" => is_html_ok(p) && match f {
            "All" => true,
            "Contains Structured Data" => p.sd_count > 0,
            "Missing" => p.sd_count == 0,
            "Contains Product Schema" => p.sd_types.iter().any(|t| t.eq_ignore_ascii_case("Product")),
            "Contains Article Schema" => p.sd_types.iter().any(|t| t.to_lowercase().contains("article") || t.eq_ignore_ascii_case("BlogPosting")),
            _ => p.sd_types.iter().any(|t| t.eq_ignore_ascii_case("FAQPage")),
        },
        "Social" => is_html_ok(p) && match f {
            "All" => true,
            "Missing Open Graph Title" => p.og_title.is_empty(),
            "Missing Open Graph Description" => p.og_desc.is_empty(),
            "Missing Open Graph Image" => p.og_image.is_empty(),
            _ => p.twitter_card.is_empty(),
        },
        "Sitemaps" => c.has_sitemap && p.internal && match f {
            "All" => true,
            "URLs in Sitemap" => c.sitemap.contains(&p.url),
            "URLs Not in Sitemap" => is_html_ok(p) && !c.sitemap.contains(&p.url),
            "Orphan URLs" => c.sitemap.contains(&p.url) && n_in == 0,
            _ => c.sitemap.contains(&p.url) && p.indexability != "Indexable",
        },
        "AMP" => is_html_ok(p) && (f == "All" || !p.amp_url.is_empty()),
        "Validation" => is_html_ok(p) && match f {
            "All" => true,
            "Missing Viewport Meta" => !p.viewport,
            "Missing HTML Lang" => p.html_lang.is_empty(),
            _ => p.heading_levels.windows(2).any(|w| w[1] > w[0] + 1) || p.heading_levels.first().map(|f| *f > 1).unwrap_or(false),
        },
        "Custom Search" => is_html_ok(p) && !p.custom_search.is_empty() && match f {
            "All" => true,
            "Contains" => p.custom_search.iter().zip(&c.search_contains).any(|(n, want)| *want && *n > 0),
            _ => p.custom_search.iter().zip(&c.search_contains).any(|(n, want)| !*want && *n == 0),
        },
        "Custom Extraction" => is_html_ok(p) && !p.custom_extract.is_empty() && (f == "All" || p.custom_extract.iter().any(|e| !e.is_empty())),
        _ => true,
    }
}

pub fn cell(col: &str, p: &Page, c: &Ctx) -> String {
    let n = |s: &str| s.chars().count().to_string();
    let pxw = |s: &str| format!("{}", px(s) as usize);
    let h = |v: &Vec<String>, i: usize| v.get(i).cloned().unwrap_or_default();
    let hl = |i: usize| p.hreflang.get(i).map(|x| format!("{} {}", x.0, x.1)).unwrap_or_default();
    match col {
        "Address" => p.url.clone(),
        "Content Type" => p.content_type.clone(),
        "Status Code" => if p.status_code == 0 { String::new() } else { p.status_code.to_string() },
        "Status" => p.status.clone(),
        "Indexability" => p.indexability.clone(),
        "Indexability Status" => p.indexability_status.clone(),
        "Title 1" => p.title.clone(),
        "Title 1 Length" => n(&p.title),
        "Title 1 Pixel Width" => pxw(&p.title),
        "Meta Description 1" => p.desc.clone(),
        "Meta Description 1 Length" => n(&p.desc),
        "Meta Description 1 Pixel Width" => pxw(&p.desc),
        "H1-1" => h(&p.h1, 0),
        "H1-1 Length" => n(&h(&p.h1, 0)),
        "H1-2" => h(&p.h1, 1),
        "H2-1" => h(&p.h2, 0),
        "H2-1 Length" => n(&h(&p.h2, 0)),
        "H2-2" => h(&p.h2, 1),
        "Word Count" => if p.kind == "HTML" { p.words.to_string() } else { String::new() },
        "Size (bytes)" => p.size.to_string(),
        "Crawl Depth" => p.depth.to_string(),
        "Inlinks" => c.inlinks.get(&p.url).copied().unwrap_or(0).to_string(),
        "Outlinks" => p.outlinks.to_string(),
        "Response Time" => format!("{:.3}", p.response_ms as f64 / 1000.0),
        "Redirect URI" => p.redirect_url.clone(),
        "Canonical Link Element 1" => h(&p.canonical, 0),
        "Meta Robots 1" => p.robots.clone(),
        "hreflang 1" => hl(0),
        "hreflang 2" => hl(1),
        "hreflang 3" => hl(2),
        "HTML Lang" => p.html_lang.clone(),
        "rel=next" => p.rel_next.clone(),
        "rel=prev" => p.rel_prev.clone(),
        "Structured Data Items" => p.sd_count.to_string(),
        "AMP URL" => p.amp_url.clone(),
        "Schema Types" => p.sd_types.join(", "),
        "OG Title" => p.og_title.clone(),
        "OG Image" => p.og_image.clone(),
        "Twitter Card" => p.twitter_card.clone(),
        "Link Score" => c.scores.get(&p.url).map(|s| format!("{:.0}", s)).unwrap_or_default(),
        "Meta Keywords 1" => p.meta_keywords.clone(),
        "Text Ratio" => if p.kind == "HTML" { format!("{:.2}", p.text_ratio) } else { String::new() },
        "Flesch Reading Ease" => if p.words > 0 { format!("{:.1}", p.flesch) } else { String::new() },
        "Hash" => if p.kind == "HTML" { format!("{:016x}", p.text_hash) } else { String::new() },
        "Last Modified" => p.last_modified.clone(),
        "Forms" => p.forms.to_string(),
        "External Outlinks" => p.link_info.iter().filter(|x| x.kind == "Hyperlink" && url::Url::parse(&x.target).ok().and_then(|u| u.host_str().map(|h| root_domain(h) != root_domain(&c.host))).unwrap_or(false)).count().to_string(),
        _ if col.starts_with("Search: ") => c.search_names.iter().position(|n| n == &col[8..]).and_then(|i| p.custom_search.get(i)).map(|x| x.to_string()).unwrap_or_default(),
        _ if col.starts_with("Extractor: ") => c.extract_names.iter().position(|n| n == &col[11..]).and_then(|i| p.custom_extract.get(i)).cloned().unwrap_or_default(),
        _ => String::new(),
    }
}

// kind: 0 Issue, 1 Warning, 2 Opportunity; prio: 0 High, 1 Medium, 2 Low.
// Type and priority are estimated (the original keeps them in obfuscated enums); text is written for Tadpole Spider.
pub struct Issue {
    pub tab: &'static str,
    pub filter: &'static str,
    pub kind: u8,
    pub prio: u8,
    pub desc: &'static str,
    pub fix: &'static str,
}
pub const KINDS: [&str; 3] = ["Issue", "Warning", "Opportunity"];
pub const PRIOS: [&str; 3] = ["High", "Medium", "Low"];
const fn i(tab: &'static str, filter: &'static str, kind: u8, prio: u8, desc: &'static str, fix: &'static str) -> Issue {
    Issue { tab, filter, kind, prio, desc, fix }
}
pub const ISSUES: &[Issue] = &[
    i("Response Codes", "No Response", 0, 0, "URLs that did not answer: timeouts, refused connections, DNS or malformed addresses.", "Fix malformed links, try another user-agent or a slower crawl speed, and check the server is up."),
    i("Response Codes", "Client Error (4xx)", 0, 0, "URLs that return a 4xx status such as 404 Not Found, so visitors and search engines hit a dead end.", "Fix or remove the broken links pointing at them, or redirect the old address to a relevant live page."),
    i("Response Codes", "Server Error (5xx)", 0, 0, "URLs where the server failed to respond correctly (500, 503 and similar).", "Check server logs and load; lower the crawl speed and re-crawl to confirm."),
    i("Response Codes", "Redirect Loop", 0, 0, "Redirects that eventually point back to where they started, so the page never loads.", "Break the loop so the first URL ends in a single live page."),
    i("Response Codes", "Redirect Chain", 1, 0, "URLs that redirect through more than one hop before reaching the final page.", "Point links and the first redirect straight at the final destination."),
    i("Response Codes", "Redirection (3xx)", 1, 2, "URLs that redirect to another address.", "Update internal links to the final URL so the redirect is not needed."),
    i("Response Codes", "Blocked by Robots.txt", 1, 2, "URLs the robots.txt file told the spider not to crawl.", "Check the block is intended; unblock pages that should be found."),
    i("Security", "HTTP URLs", 0, 0, "Internal URLs served over plain HTTP instead of HTTPS.", "Serve everything over HTTPS and redirect HTTP to it."),
    i("Security", "Mixed Content", 0, 0, "HTTPS pages loading images, scripts or styles over HTTP.", "Change those resource links to HTTPS."),
    i("Security", "Form on HTTP URL", 0, 1, "Pages on HTTP that contain a form.", "Move the page to HTTPS so form data is encrypted."),
    i("Security", "Unsafe Cross-Origin Links", 1, 2, "External links opening a new tab with no rel=noopener.", "Add rel=\"noopener\" (or noreferrer) to links using target=_blank."),
    i("Security", "Protocol-Relative Resource Links", 1, 2, "Resources linked with a leading // instead of https://.", "Use explicit https:// links."),
    i("Security", "Missing HSTS Header", 1, 2, "HTTPS responses without a Strict-Transport-Security header.", "Add the header so browsers always use HTTPS."),
    i("Security", "Missing X-Content-Type-Options Header", 1, 2, "Responses without X-Content-Type-Options: nosniff.", "Add the header with value nosniff."),
    i("Security", "Missing X-Frame-Options Header", 1, 2, "HTML pages that can be framed by other sites.", "Add X-Frame-Options or a CSP frame-ancestors rule."),
    i("Security", "Missing Content-Security-Policy Header", 1, 2, "HTML pages without a Content-Security-Policy header.", "Add a policy that limits where scripts and content may load from."),
    i("Security", "Missing Secure Referrer-Policy Header", 1, 2, "HTML pages without a privacy-friendly Referrer-Policy.", "Add Referrer-Policy such as strict-origin-when-cross-origin."),
    i("Page Titles", "Missing", 0, 0, "Pages with no <title>, which search engines use as the headline in results.", "Write a short, unique title that describes each page."),
    i("Page Titles", "Duplicate", 1, 1, "Pages sharing the same title as another page.", "Give each page its own descriptive title."),
    i("Page Titles", "Over 60 Characters", 2, 2, "Titles longer than the character limit that may be cut off in results.", "Shorten the title and put key words first."),
    i("Page Titles", "Below 30 Characters", 2, 2, "Short titles that may waste space in search results.", "Expand the title with useful descriptive words."),
    i("Page Titles", "Over 561 Pixels", 2, 2, "Titles wider than the desktop result width.", "Shorten the title."),
    i("Page Titles", "Below 200 Pixels", 2, 2, "Titles much narrower than the space available.", "Use more of the available width."),
    i("Page Titles", "Same as H1", 2, 2, "Pages whose title is identical to the main heading.", "Differentiate them to target more phrases."),
    i("Meta Description", "Missing", 2, 2, "Pages without a meta description, so search engines pick their own snippet.", "Write a unique summary that invites clicks."),
    i("Meta Description", "Duplicate", 2, 2, "Pages sharing the same meta description.", "Write unique descriptions."),
    i("Meta Description", "Over 155 Characters", 2, 2, "Descriptions longer than the limit that may be truncated.", "Shorten the description."),
    i("Meta Description", "Below 70 Characters", 2, 2, "Descriptions that are very short.", "Expand them to use the available space."),
    i("Meta Description", "Over 985 Pixels", 2, 2, "Descriptions wider than the desktop snippet.", "Shorten the description."),
    i("Meta Description", "Below 400 Pixels", 2, 2, "Descriptions much narrower than the snippet.", "Use more of the available width."),
    i("H1", "Missing", 0, 1, "Pages with no <h1> heading.", "Add a clear main heading describing the page."),
    i("H1", "Duplicate", 2, 2, "Pages sharing the same H1.", "Make each H1 specific to its page."),
    i("H1", "Over 70 Characters", 2, 2, "Very long H1 headings.", "Make the heading concise."),
    i("H1", "Multiple", 2, 2, "Pages with more than one H1.", "Use a single H1 and structure the rest with H2s."),
    i("H2", "Missing", 2, 2, "Pages without any H2 subheading.", "Break content into sections with H2s."),
    i("H2", "Duplicate", 2, 2, "Pages sharing the same first H2.", "Make subheadings specific."),
    i("H2", "Over 70 Characters", 2, 2, "Very long H2 headings.", "Shorten them."),
    i("H2", "Multiple", 2, 2, "Pages with more than one H2 (usually fine).", "Review only if unintended."),
    i("Images", "Over 100 KB", 2, 1, "Images larger than the size limit, which slow pages down.", "Compress or resize the images."),
    i("Images", "Missing Alt Text", 0, 2, "Images with empty alt text, hurting accessibility and image search.", "Add a short description in the alt attribute."),
    i("Images", "Missing Alt Attribute", 0, 2, "Images with no alt attribute at all.", "Add alt=\"\" for decorative images or a description otherwise."),
    i("Images", "Alt Text Over 100 Characters", 2, 2, "Very long alt text.", "Keep alt text short and descriptive."),
    i("Canonicals", "Canonicalised", 1, 1, "Pages whose canonical points to a different URL, so they are not indexed themselves.", "Check the canonical target is correct."),
    i("Canonicals", "Missing", 2, 2, "Pages without a canonical link element.", "Add a self-referencing canonical."),
    i("Canonicals", "Multiple", 0, 0, "Pages declaring more than one canonical.", "Keep exactly one canonical."),
    i("Directives", "Noindex", 1, 1, "Pages telling search engines not to index them.", "Confirm each noindex is intentional."),
    i("Directives", "Nofollow", 1, 2, "Pages telling search engines not to follow their links.", "Confirm this is intentional."),
    i("URL", "Non ASCII Characters", 2, 2, "URLs containing non-ASCII characters.", "Use simple ASCII URLs where possible."),
    i("URL", "Underscores", 2, 2, "URLs using underscores instead of hyphens.", "Use hyphens to separate words."),
    i("URL", "Uppercase", 2, 2, "URLs containing uppercase letters.", "Use lowercase and redirect variants."),
    i("URL", "Multiple Slashes", 2, 2, "URLs with repeated // in the path.", "Remove the extra slashes."),
    i("URL", "Repetitive Path", 2, 2, "URLs repeating the same folder several times.", "Fix the link or rewrite rule creating them."),
    i("URL", "Contains Space", 0, 1, "URLs containing spaces.", "Replace spaces with hyphens."),
    i("URL", "Parameters", 2, 2, "URLs with query parameters.", "Make sure parameter URLs are intended and canonicalised."),
    i("URL", "Over 115 Characters", 2, 2, "Very long URLs.", "Shorten them."),
    i("Content", "Exact Duplicates", 1, 1, "Pages whose visible text is identical to another page.", "Merge, redirect or canonicalise the duplicates."),
    i("Content", "Near Duplicates", 1, 1, "Pages whose text is very similar (not identical) to another page.", "Differentiate the content or consolidate the pages."),
    i("Links", "High External Outlinks", 2, 2, "Pages with a large number of external links.", "Check they are all useful and consider nofollow where appropriate."),
    i("Links", "Internal Outlinks With No Anchor Text", 2, 2, "Internal links with no link text, which gives search engines no context.", "Add descriptive anchor text or alt text."),
    i("Links", "Non-Descriptive Anchor Text In Internal Outlinks", 2, 2, "Internal links using generic text such as \"click here\".", "Use anchor text that describes the target page."),
    i("Links", "High Crawl Depth", 2, 2, "Pages that are many clicks away from the start page.", "Link to important pages from higher up the site."),
    i("Content", "Low Content", 1, 1, "Pages with fewer words than the low-content limit.", "Add useful content or consider removing the page."),
    i("Links", "Links To Broken URLs", 0, 0, "Pages that link to URLs returning 4xx/5xx errors: visitors and crawlers hit dead ends and link equity is wasted.", "Update or remove each broken link, or redirect the dead URL to a relevant page."),
    i("Links", "Links To Redirects", 1, 2, "Pages linking to URLs that redirect, adding a needless hop.", "Link straight to the final URL."),
    i("Links", "Only One Internal Inlink", 2, 2, "Pages that receive a single internal link, so they get little authority.", "Add contextual links from related, stronger pages."),
    i("Links", "No Internal Inlinks", 1, 1, "Pages found only through the sitemap or redirects, with no internal links pointing to them.", "Link to them from relevant pages or remove them."),
    i("Content", "Hard To Read", 2, 2, "Pages with a very low reading-ease score, which are hard for most visitors to read.", "Use shorter sentences and simpler words."),
    i("Content", "Keyword Stuffing", 1, 1, "Pages where one word makes up more than 5% of the text, which can look spammy.", "Rewrite naturally and use synonyms."),
    i("Content", "Title Words Not In H1", 2, 2, "Pages whose title and main heading share no important words, which can confuse relevance.", "Align the title and H1 around the same topic."),
    i("Social", "Missing Open Graph Title", 2, 2, "Pages without og:title, so shared links may show a poor headline.", "Add Open Graph title tags."),
    i("Social", "Missing Open Graph Description", 2, 2, "Pages without og:description for social sharing.", "Add Open Graph description tags."),
    i("Social", "Missing Open Graph Image", 2, 1, "Pages without og:image, so shared links show no picture.", "Add a 1200x630 og:image."),
    i("Social", "Missing Twitter Card", 2, 2, "Pages without a twitter:card tag.", "Add twitter:card (e.g. summary_large_image)."),
    i("Validation", "Skipped Heading Levels", 2, 2, "Pages whose headings jump levels (for example H1 to H3), hurting structure and accessibility.", "Use heading levels in order."),
    i("Hreflang", "Non-200 hreflang URLs", 0, 0, "hreflang entries pointing at URLs that do not return 200.", "Point hreflang at live pages."),
    i("Hreflang", "Missing Return Links", 0, 0, "hreflang targets that do not link back.", "Add reciprocal hreflang annotations."),
    i("Hreflang", "Missing Self Reference", 1, 2, "Pages with hreflang but no entry for themselves.", "Add a self-referencing hreflang."),
    i("Hreflang", "Missing X-Default", 2, 2, "hreflang sets with no x-default fallback.", "Add an x-default entry."),
    i("Pagination", "Non-200 Pagination URLs", 0, 1, "rel=next/prev URLs that do not return 200.", "Point them at live pages."),
    i("Structured Data", "Missing", 2, 2, "Pages with no structured data.", "Add schema.org markup where it fits."),
    i("Sitemaps", "URLs Not in Sitemap", 1, 2, "Indexable pages found by crawling but absent from the XML sitemap.", "Add them to the sitemap."),
    i("Sitemaps", "Orphan URLs", 1, 1, "Sitemap URLs with no internal links pointing at them.", "Link to them from relevant pages."),
    i("Sitemaps", "Non-Indexable URLs in Sitemap", 0, 0, "Sitemap URLs that are redirected, broken or noindex.", "Keep only indexable 200 pages in the sitemap."),
    i("Validation", "Missing Viewport Meta", 1, 1, "Pages without a viewport meta tag, poor on mobile.", "Add <meta name=\"viewport\" ...>."),
    i("Validation", "Missing HTML Lang", 2, 2, "Pages whose <html> has no lang attribute.", "Add the page language."),
];

// Site health score 0-100 (own formula, estimated): each issue subtracts weight * sqrt(share of URLs affected).
pub fn health_score(rows: &[(usize, usize)], total_html: usize) -> f32 {
    if total_html == 0 {
        return 100.0;
    }
    let mut penalty = 0.0f32;
    for (i, n) in rows {
        let x = &ISSUES[*i];
        let w = [[12.0, 8.0, 5.0], [6.0, 4.0, 2.0], [3.0, 2.0, 1.0]][x.kind as usize][x.prio as usize];
        penalty += w * (*n as f32 / total_html as f32).min(1.0).sqrt();
    }
    (100.0 - penalty).clamp(0.0, 100.0)
}
pub fn grade(score: f32) -> &'static str {
    match score as u32 { 90..=100 => "A", 80..=89 => "B", 65..=79 => "C", 50..=64 => "D", _ => "F" }
}
// How much fixing an issue helps: weight * share of URLs affected.
pub fn impact(i: usize, n: usize, total: usize) -> f32 {
    let x = &ISSUES[i];
    [[12.0, 8.0, 5.0], [6.0, 4.0, 2.0], [3.0, 2.0, 1.0]][x.kind as usize][x.prio as usize] * (n as f32 / total.max(1) as f32).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_issue_points_at_a_real_filter() {
        for x in ISSUES {
            let t = &TABS[tab_index(x.tab)];
            assert_eq!(t.name, x.tab);
            assert!(t.filters.contains(&x.filter), "{} / {}", x.tab, x.filter);
        }
    }
    #[test]
    fn health_is_bounded() {
        assert_eq!(health_score(&[], 10), 100.0);
        let all: Vec<(usize, usize)> = (0..ISSUES.len()).map(|i| (i, 10)).collect();
        assert!(health_score(&all, 10) >= 0.0);
        assert_eq!(grade(95.0), "A");
        assert_eq!(grade(10.0), "F");
    }
    #[test]
    fn pixel_estimate_scales() {
        assert!(px("abcd") < px("abcdefgh"));
    }
}
