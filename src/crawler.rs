use crate::config::Config;
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct LinkInfo {
    pub target: String,
    pub anchor: String,
    pub nofollow: bool,
    pub kind: String, // Hyperlink, Image
    pub position: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub url: String,
    pub internal: bool,
    pub kind: String, // HTML, CSS, JavaScript, Images, PDF, Other, Unknown
    pub status_code: u16, // 0 = no response
    pub status: String,
    pub blocked: bool,
    pub content_type: String,
    pub size: usize,
    pub response_ms: u128,
    pub depth: u32,
    pub title: String,
    pub desc: String,
    pub meta_keywords: String,
    pub h1: Vec<String>,
    pub h2: Vec<String>,
    pub canonical: Vec<String>,
    pub robots: String,
    pub indexability: String,
    pub indexability_status: String,
    pub words: usize,
    pub outlinks: usize,
    pub redirect_url: String,
    pub img_alts: Vec<(String, usize)>, // (img url, alt text length; 0 = no text)
    pub img_no_alt_attr: usize,
    pub mixed_content: bool,
    pub hsts: bool,
    pub xcto: bool,
    pub xfo: bool,
    pub csp: bool,
    pub referrer: bool,
    pub links: Vec<String>,
    pub link_info: Vec<LinkInfo>,
    pub hreflang: Vec<(String, String)>,
    pub amp_url: String,
    pub rel_next: String,
    pub rel_prev: String,
    pub sd_count: usize,
    pub text_hash: u64,
    pub near_hash: u64,
    pub html_lang: String,
    pub viewport: bool,
    pub unsafe_cross_origin: bool,
    pub form_on_http: bool,
    pub protocol_relative: bool,
    pub forms: usize,
    pub text_ratio: f32,
    pub flesch: f32,
    pub last_modified: String,
    pub meta_refresh: String,
    pub headers: Vec<(String, String)>,
    pub top_words: Vec<(String, u32)>,
    pub og_title: String,
    pub og_desc: String,
    pub og_image: String,
    pub twitter_card: String,
    pub heading_levels: Vec<u8>,
    pub sd_types: Vec<String>,
    pub custom_search: Vec<usize>,
    pub custom_extract: Vec<String>,
}

#[derive(Default)]
pub struct Shared {
    pub queue: VecDeque<(String, u32)>,
    pub seen: HashSet<String>,
    pub pages: Vec<Page>,
    pub inlinks: HashMap<String, usize>,
    pub in_flight: usize,
    pub paused: bool,
    pub stop: bool,
    pub rules: Vec<(bool, regex::Regex, usize)>, // robots.txt (allow?, pattern, length)
    pub host: String,
    pub sitemap: Vec<String>,
    pub start_folder: String,
    pub per_depth: HashMap<u32, usize>,
    pub hsts: HashSet<String>,
    pub next_slot: Option<Instant>,
}
pub type Handle = Arc<Mutex<Shared>>;

pub fn normalize(u: &url::Url) -> String {
    let mut u = u.clone();
    u.set_fragment(None);
    u.to_string()
}

struct Rx {
    include: Vec<regex::Regex>,
    exclude: Vec<regex::Regex>,
    rewrite: Vec<(regex::Regex, String)>,
    drop_params: Vec<String>,
    search: Vec<regex::Regex>,
    extract: Vec<(Option<Selector>, Option<regex::Regex>)>,
    skip: Vec<Selector>,
    cdns: Vec<String>,
    auth: Option<String>,
    headers: Vec<(String, String)>,
}

fn lines(s: &str) -> Vec<String> {
    s.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

fn build_rx(cfg: &Config) -> Rx {
    let re = |s: &str| lines(s).iter().filter_map(|l| regex::Regex::new(l).ok()).collect::<Vec<_>>();
    Rx {
        include: re(&cfg.include),
        exclude: re(&cfg.exclude),
        rewrite: lines(&cfg.regex_replace).iter().filter_map(|l| l.split_once("=>").and_then(|(a, b)| regex::Regex::new(a.trim()).ok().map(|r| (r, b.trim().to_string())))).collect(),
        drop_params: lines(&cfg.remove_params),
        search: cfg.searches.iter().filter_map(|s| regex::Regex::new(&s.pattern).ok()).collect(),
        extract: cfg.extractions.iter().map(|e| if e.css { (Selector::parse(&e.expr).ok(), None) } else { (None, regex::Regex::new(&e.expr).ok()) }).collect(),
        skip: cfg.content_exclude.split(',').filter_map(|s| Selector::parse(s.trim()).ok()).collect(),
        cdns: lines(&cfg.cdns),
        auth: (!cfg.auth_user.is_empty()).then(|| format!("Basic {}", b64(&format!("{}:{}", cfg.auth_user, cfg.auth_pass)))),
        headers: lines(&cfg.custom_headers).iter().filter_map(|l| l.split_once(':').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).collect(),
    }
}

fn b64(s: &str) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in s.as_bytes().chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() { o.push(T[(n >> (18 - 6 * i) & 63) as usize] as char) } else { o.push('=') }
        }
    }
    o
}

fn agent(cfg: &Config) -> ureq::Agent {
    let mut b = ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(cfg.timeout_s)).user_agent(&cfg.user_agent);
    if let Ok(p) = ureq::Proxy::new(cfg.proxy.trim()) {
        if !cfg.proxy.trim().is_empty() {
            b = b.proxy(p);
        }
    }
    b.build()
}

fn req(ag: &ureq::Agent, rx: &Rx, head: bool, u: &str) -> Result<ureq::Response, ureq::Error> {
    let mut r = if head { ag.head(u) } else { ag.get(u) };
    for (k, v) in &rx.headers {
        r = r.set(k, v);
    }
    if let Some(a) = &rx.auth {
        r = r.set("Authorization", a);
    }
    r.call()
}

fn root_domain(h: &str) -> &str {
    h.strip_prefix("www.").unwrap_or(h)
}

pub fn start(start_urls: &str, cfg: Config) -> Option<Handle> {
    let mut firsts = vec![];
    for l in lines(start_urls) {
        let raw = if l.contains("://") { l } else { format!("https://{l}") };
        if let Ok(u) = url::Url::parse(&raw) {
            if u.host_str().is_some() {
                firsts.push(u);
            }
        }
    }
    let u = firsts.first()?.clone();
    let sh = Arc::new(Mutex::new(Shared { host: u.host_str()?.to_string(), ..Default::default() }));
    let rx = build_rx(&cfg);
    {
        let ag = agent(&cfg);
        let mut s = sh.lock().unwrap();
        let path = u.path();
        s.start_folder = path[..path.rfind('/').map(|i| i + 1).unwrap_or(1)].to_string();
        for f in &firsts {
            let n = rewrite(&cfg, &rx, f.as_str());
            if s.seen.insert(n.clone()) {
                s.queue.push_back((n, 0));
            }
        }
        if cfg.robots_mode != 1 || !cfg.custom_robots.trim().is_empty() {
            let mut text = cfg.custom_robots.clone();
            let mut sitemaps = lines(&cfg.sitemap_urls);
            let fetched = req(&ag, &rx, false, u.join("/robots.txt").unwrap().as_str()).ok().and_then(|r| r.into_string().ok()).unwrap_or_default();
            if cfg.auto_discover_sitemaps {
                for l in fetched.lines() {
                    if let Some(v) = l.trim().to_lowercase().strip_prefix("sitemap:").map(|_| l.trim()[8..].trim().to_string()) {
                        sitemaps.push(v);
                    }
                }
                if sitemaps.is_empty() {
                    sitemaps.push(u.join("/sitemap.xml").unwrap().to_string());
                }
            }
            if text.trim().is_empty() {
                text = fetched;
            }
            s.rules = parse_robots(&text, &cfg.robots_user_agent);
            if cfg.crawl_linked_sitemaps && !cfg.list_mode {
                let mut found = vec![];
                for sm in sitemaps.iter().take(10) {
                    collect_sitemap(&ag, &rx, sm, &mut found, 0);
                }
                for l in found {
                    if let Ok(pu) = url::Url::parse(&l) {
                        let n = rewrite(&cfg, &rx, pu.as_str());
                        s.sitemap.push(n.clone());
                        if pu.host_str() == Some(s.host.as_str()) && s.seen.insert(n.clone()) {
                            s.queue.push_back((n, 1));
                        }
                    }
                }
            }
        }
    }
    for _ in 0..cfg.threads.max(1) {
        let (sh, cfg) = (sh.clone(), cfg.clone());
        std::thread::spawn(move || worker(sh, cfg));
    }
    Some(sh)
}

fn collect_sitemap(ag: &ureq::Agent, rx: &Rx, u: &str, out: &mut Vec<String>, level: u8) {
    let Ok(resp) = req(ag, rx, false, u) else { return };
    let Ok(t) = resp.into_string() else { return };
    let is_index = t.contains("<sitemapindex");
    for part in t.split("<loc>").skip(1) {
        if let Some(l) = part.split("</loc>").next() {
            let l = l.trim().replace("&amp;", "&");
            if is_index && level < 2 {
                collect_sitemap(ag, rx, &l, out, level + 1);
            } else if !is_index && out.len() < 50_000 {
                out.push(l);
            }
        }
    }
}

// Rules for our robots user-agent (or *): longest matching Allow/Disallow wins; supports * and $.
fn parse_robots(t: &str, ua: &str) -> Vec<(bool, regex::Regex, usize)> {
    let ua = ua.to_lowercase();
    let (mut mine, mut star, mut cur_match, mut cur_star, mut last_was_ua) = (vec![], vec![], false, false, false);
    for l in t.lines() {
        let l = l.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = l.split_once(':') else { continue };
        let (k, v) = (k.trim().to_lowercase(), v.trim());
        if k == "user-agent" {
            if !last_was_ua {
                cur_match = false;
                cur_star = false;
            }
            let v = v.to_lowercase();
            cur_star |= v == "*";
            cur_match |= v != "*" && ua.contains(&v);
            last_was_ua = true;
            continue;
        }
        last_was_ua = false;
        if (k == "disallow" || k == "allow") && !v.is_empty() {
            let pat = format!("^{}", regex::escape(v).replace("\\*", ".*").replace("\\$", "$"));
            if let Ok(r) = regex::Regex::new(&pat) {
                let item = (k == "allow", r, v.len());
                if cur_match { mine.push(item.clone()) } else if cur_star { star.push(item) }
            }
        }
    }
    if mine.is_empty() { star } else { mine }
}

fn allowed(rules: &[(bool, regex::Regex, usize)], path_q: &str) -> bool {
    rules.iter().filter(|r| r.1.is_match(path_q)).max_by_key(|r| (r.2, r.0)).map(|r| r.0).unwrap_or(true)
}

fn rewrite(cfg: &Config, rx: &Rx, raw: &str) -> String {
    let Ok(mut u) = url::Url::parse(raw) else { return raw.to_string() };
    if !cfg.crawl_fragments {
        u.set_fragment(None);
    }
    if cfg.remove_all_params {
        u.set_query(None);
    } else if !rx.drop_params.is_empty() && u.query().is_some() {
        let keep: Vec<(String, String)> = u.query_pairs().filter(|(k, _)| !rx.drop_params.iter().any(|d| d == k.as_ref())).map(|(k, v)| (k.to_string(), v.to_string())).collect();
        if keep.is_empty() { u.set_query(None) } else { u.query_pairs_mut().clear().extend_pairs(keep); }
    }
    let mut s = u.to_string();
    if cfg.lowercase_urls {
        s = s.to_lowercase();
    }
    for (r, rep) in &rx.rewrite {
        s = r.replace_all(&s, rep.as_str()).to_string();
    }
    s
}

fn worker(sh: Handle, cfg: Config) {
    let ag = agent(&cfg);
    let rx = build_rx(&cfg);
    loop {
        let (job, wait) = {
            let mut s = sh.lock().unwrap();
            if s.stop {
                return;
            }
            let full = cfg.limit_total && s.pages.len() + s.in_flight >= cfg.max_urls;
            if s.paused || full {
                (None, Duration::ZERO)
            } else {
                let j = s.queue.pop_front();
                let mut wait = Duration::ZERO;
                if j.is_some() {
                    s.in_flight += 1;
                    if cfg.limit_rate && cfg.max_rate > 0.0 {
                        let now = Instant::now();
                        let slot = s.next_slot.map(|t| t.max(now)).unwrap_or(now);
                        s.next_slot = Some(slot + Duration::from_secs_f32(1.0 / cfg.max_rate));
                        wait = slot - now;
                    }
                }
                (j, wait)
            }
        };
        match job {
            None => {
                let s = sh.lock().unwrap();
                let full = cfg.limit_total && s.pages.len() + s.in_flight >= cfg.max_urls;
                if !s.paused && s.in_flight == 0 && (s.queue.is_empty() || full) {
                    return;
                }
                drop(s);
                std::thread::sleep(Duration::from_millis(50));
            }
            Some((u, d)) => {
                std::thread::sleep(wait);
                let page = fetch(&ag, &sh, &cfg, &rx, &u, d);
                finish(&sh, &cfg, &rx, page, d);
            }
        }
    }
}

enum Scope {
    In,
    Check,
    Skip,
}

fn scope(cfg: &Config, rx: &Rx, s: &Shared, u: &url::Url) -> Scope {
    let host = u.host_str().unwrap_or("");
    let base = root_domain(&s.host);
    let same = host == s.host
        || root_domain(host) == base
        || (cfg.crawl_all_subdomains && host.ends_with(&format!(".{base}")))
        || rx.cdns.iter().any(|c| host == c.as_str());
    if !same {
        return if cfg.crawl_external_links { Scope::Check } else { Scope::Skip };
    }
    if !cfg.crawl_outside_folder && !u.path().starts_with(&s.start_folder) && host == s.host {
        return if cfg.check_links_outside_folder { Scope::Check } else { Scope::Skip };
    }
    Scope::In
}

fn finish(sh: &Handle, cfg: &Config, rx: &Rx, page: Page, d: u32) {
    let mut s = sh.lock().unwrap();
    let noindex = page.robots.contains("noindex");
    let canonicalised = page.indexability_status == "Canonicalised";
    let hide = (cfg.respect_noindex && noindex) || (cfg.respect_canonical && canonicalised) || (page.blocked && page.internal && !cfg.show_internal_blocked) || (page.blocked && !page.internal && !cfg.show_external_blocked);
    for l in &page.links {
        *s.inlinks.entry(l.clone()).or_insert(0) += 1;
        if cfg.list_mode && !(cfg.always_follow_redirects || cfg.always_follow_canonicals) {
            continue;
        }
        let Ok(pu) = url::Url::parse(l) else { continue };
        let mut n = rewrite(cfg, rx, l);
        if cfg.respect_hsts && n.starts_with("http://") && pu.host_str().map(|h| s.hsts.contains(h)).unwrap_or(false) {
            n = n.replacen("http://", "https://", 1);
        }
        if s.seen.contains(&n) {
            continue;
        }
        let internal_ok = match scope(cfg, rx, &s, &pu) {
            Scope::Skip => false,
            Scope::Check => true,
            Scope::In => true,
        };
        let is_in = matches!(scope(cfg, rx, &s, &pu), Scope::In);
        let nd = d + 1;
        let segs = pu.path().split('/').filter(|x| !x.is_empty()).count().saturating_sub(1);
        let blocked_by_limits = (is_in && cfg.limit_depth && nd > cfg.max_depth)
            || (cfg.limit_folder_depth && segs > cfg.max_folder_depth)
            || (cfg.limit_query_strings && pu.query_pairs().count() > cfg.max_query_strings)
            || (cfg.limit_url_length && n.len() > cfg.max_url_length)
            || (cfg.limit_per_depth && s.per_depth.get(&nd).copied().unwrap_or(0) >= cfg.max_per_depth);
        let filtered = rx.exclude.iter().any(|r| r.is_match(&n)) || (!rx.include.is_empty() && !rx.include.iter().any(|r| r.is_match(&n)));
        if internal_ok && !blocked_by_limits && !(filtered && is_in) {
            s.seen.insert(n.clone());
            *s.per_depth.entry(nd).or_insert(0) += 1;
            s.queue.push_back((n, nd));
        }
    }
    if !hide {
        s.pages.push(page);
    }
    s.in_flight -= 1;
}

fn status_text(c: u16) -> String {
    match c {
        0 => "No Response", 200 => "OK", 201 => "Created", 204 => "No Content", 301 => "Moved Permanently",
        302 => "Found", 303 => "See Other", 307 => "Temporary Redirect", 308 => "Permanent Redirect",
        400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", 410 => "Gone",
        429 => "Too Many Requests", 500 => "Internal Server Error", 502 => "Bad Gateway",
        503 => "Service Unavailable", 504 => "Gateway Timeout",
        _ => "",
    }
    .into()
}

fn kind_of(ct: &str) -> &'static str {
    let c = ct.to_lowercase();
    if c.contains("html") { "HTML" } else if c.contains("css") { "CSS" } else if c.contains("javascript") { "JavaScript" }
    else if c.starts_with("image/") { "Images" } else if c.contains("pdf") { "PDF" } else if c.is_empty() { "Unknown" } else { "Other" }
}

fn fetch(ag: &ureq::Agent, sh: &Handle, cfg: &Config, rx: &Rx, u: &str, depth: u32) -> Page {
    let parsed = url::Url::parse(u).unwrap();
    let (is_in, rules_block) = {
        let s = sh.lock().unwrap();
        let q = format!("{}{}", parsed.path(), parsed.query().map(|q| format!("?{q}")).unwrap_or_default());
        (cfg.list_mode || matches!(scope(cfg, rx, &s, &parsed), Scope::In), cfg.robots_mode != 1 && !allowed(&s.rules, &q))
    };
    let mut p = Page { url: u.into(), internal: is_in, depth, indexability: "Indexable".into(), ..Default::default() };
    if rules_block && is_in {
        p.blocked = true;
        if cfg.robots_mode == 0 {
            p.status = "Blocked by robots.txt".into();
            p.indexability = "Non-Indexable".into();
            p.indexability_status = "Blocked by robots.txt".into();
            p.kind = "Unknown".into();
            return p;
        }
        p.indexability_status = "Blocked by robots.txt (ignored)".into();
    }
    let t = Instant::now();
    let mut res = req(ag, rx, !is_in, u);
    for _ in 0..cfg.retries_5xx {
        if matches!(&res, Err(ureq::Error::Status(c, _)) if *c >= 500) {
            res = req(ag, rx, !is_in, u);
        }
    }
    p.response_ms = t.elapsed().as_millis();
    let resp = match res {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(e) => {
            p.status = format!("{}", e.kind());
            p.kind = "Unknown".into();
            p.indexability = "Non-Indexable".into();
            p.indexability_status = "No Response".into();
            return p;
        }
    };
    p.status_code = resp.status();
    p.status = status_text(p.status_code);
    p.content_type = resp.header("content-type").unwrap_or("").to_string();
    p.kind = kind_of(&p.content_type).into();
    p.hsts = resp.header("strict-transport-security").is_some();
    p.xcto = resp.header("x-content-type-options").is_some();
    p.xfo = resp.header("x-frame-options").is_some();
    p.csp = resp.header("content-security-policy").is_some();
    p.referrer = resp.header("referrer-policy").is_some();
    p.last_modified = resp.header("last-modified").unwrap_or("").to_string();
    p.headers = resp.headers_names().iter().map(|n| (n.clone(), resp.header(n).unwrap_or("").to_string())).collect();
    if p.hsts && parsed.scheme() == "https" {
        if let Some(h) = parsed.host_str() {
            sh.lock().unwrap().hsts.insert(h.to_string());
        }
    }
    let loc = resp.header("location").map(String::from);
    p.robots = resp.header("x-robots-tag").unwrap_or("").to_lowercase();
    if (300..400).contains(&p.status_code) {
        if let Some(l) = loc.and_then(|l| parsed.join(&l).ok()) {
            p.redirect_url = normalize(&l);
            p.links.push(p.redirect_url.clone());
        }
        p.indexability = "Non-Indexable".into();
        p.indexability_status = "Redirected".into();
        return p;
    }
    if p.status_code >= 400 {
        p.indexability = "Non-Indexable".into();
        p.indexability_status = if p.status_code >= 500 { "Server Error" } else { "Client Error" }.into();
    }
    if !is_in {
        p.size = resp.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
        return p;
    }
    let mut body = vec![];
    use std::io::Read;
    let _ = resp.into_reader().take(cfg.max_page_kb * 1024).read_to_end(&mut body);
    p.size = body.len();
    if p.kind == "HTML" && p.status_code < 400 {
        parse_html(&mut p, &parsed, &String::from_utf8_lossy(&body), cfg, rx, sh);
    }
    p
}

fn position(e: ElementRef) -> &'static str {
    for a in e.ancestors().filter_map(ElementRef::wrap) {
        match a.value().name() {
            "nav" => return "Navigation",
            "header" => return "Header",
            "footer" => return "Footer",
            "aside" => return "Sidebar",
            _ => {}
        }
    }
    "Content"
}

fn walk(e: ElementRef, ex: &[Selector], out: &mut String) {
    for ch in e.children() {
        match ch.value() {
            scraper::Node::Text(t) => { out.push_str(t); out.push(' '); }
            scraper::Node::Element(el) => {
                let ce = ElementRef::wrap(ch).unwrap();
                if matches!(el.name(), "script" | "style" | "noscript") || ex.iter().any(|s| s.matches(&ce)) {
                    continue;
                }
                walk(ce, ex, out);
            }
            _ => {}
        }
    }
}

fn syllables(w: &str) -> usize {
    let mut n = 0;
    let mut prev = false;
    for c in w.chars() {
        let v = "aeiouy".contains(c.to_ascii_lowercase());
        if v && !prev { n += 1 }
        prev = v;
    }
    n.max(1)
}

const STOP: &[&str] = &["that", "this", "with", "from", "your", "have", "will", "they", "their", "there", "what", "when", "which", "were", "been", "more", "also", "than", "them", "into", "about", "would", "could", "other", "these", "some", "only"];

fn parse_html(p: &mut Page, base: &url::Url, html: &str, cfg: &Config, rx: &Rx, sh: &Handle) {
    let doc = Html::parse_document(html);
    let sel = |s: &str| Selector::parse(s).unwrap();
    let text = |e: ElementRef| e.text().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    p.title = doc.select(&sel("head title")).next().map(text).unwrap_or_default();
    p.desc = doc.select(&sel("meta[name=description i]")).next().and_then(|e| e.value().attr("content")).unwrap_or("").trim().into();
    p.meta_keywords = doc.select(&sel("meta[name=keywords i]")).next().and_then(|e| e.value().attr("content")).unwrap_or("").trim().into();
    p.h1 = doc.select(&sel("h1")).map(text).collect();
    p.h2 = doc.select(&sel("h2")).map(text).collect();
    for e in doc.select(&sel("meta[name=robots i]")) {
        p.robots += &format!(" {}", e.value().attr("content").unwrap_or("").to_lowercase());
    }
    p.robots = p.robots.trim().into();
    p.canonical = doc.select(&sel("link[rel=canonical i]")).filter_map(|e| e.value().attr("href")).map(String::from).collect();
    let mut body_text = String::new();
    if let Some(b) = doc.select(&sel("body")).next() {
        walk(b, &rx.skip, &mut body_text);
    }
    let words: Vec<&str> = body_text.split_whitespace().collect();
    p.words = words.len();
    p.text_ratio = if html.is_empty() { 0.0 } else { body_text.trim().len() as f32 * 100.0 / html.len() as f32 };
    {
        use std::hash::{Hash, Hasher};
        let norm = words.join(" ");
        let mut h = std::collections::hash_map::DefaultHasher::new();
        norm.hash(&mut h);
        p.text_hash = h.finish();
        // simhash over word trigrams for near-duplicate detection
        let mut v = [0i32; 64];
        for w in words.windows(3) {
            let mut hh = std::collections::hash_map::DefaultHasher::new();
            w.hash(&mut hh);
            let x = hh.finish();
            for (i, c) in v.iter_mut().enumerate() { *c += if x >> i & 1 == 1 { 1 } else { -1 } }
        }
        p.near_hash = v.iter().enumerate().fold(0u64, |a, (i, c)| if *c > 0 { a | 1 << i } else { a });
        let sentences = body_text.matches(['.', '!', '?']).count().max(1) as f32;
        let syl: usize = words.iter().map(|w| syllables(w)).sum();
        if !words.is_empty() {
            p.flesch = 206.835 - 1.015 * (words.len() as f32 / sentences) - 84.6 * (syl as f32 / words.len() as f32);
        }
        let mut freq: HashMap<String, u32> = HashMap::new();
        for w in &words {
            let w: String = w.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
            if w.len() >= 4 && !STOP.contains(&w.as_str()) { *freq.entry(w).or_insert(0) += 1 }
        }
        let mut f: Vec<_> = freq.into_iter().collect();
        f.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        p.top_words = f.into_iter().take(30).collect();
    }
    if p.robots.contains("noindex") {
        p.indexability = "Non-Indexable".into();
        p.indexability_status = "noindex".into();
    } else if let Some(c) = p.canonical.first() {
        if let Ok(cu) = base.join(c) {
            if normalize(&cu) != p.url {
                p.indexability = "Non-Indexable".into();
                p.indexability_status = "Canonicalised".into();
            }
        }
    }
    let host = base.host_str().unwrap_or("").to_string();
    let page_nofollow = p.robots.contains("nofollow");
    let hosts_internal = sh.lock().unwrap().host.clone();
    let add = |p: &mut Page, raw: &str, follow: bool| -> Option<url::Url> {
        let u = base.join(raw.trim()).ok()?;
        if u.scheme() != "http" && u.scheme() != "https" {
            return None;
        }
        if follow {
            let n = normalize(&u);
            if !p.links.contains(&n) && p.links.len() < cfg.max_links_per_url {
                p.links.push(n);
            }
        }
        Some(u)
    };
    // hyperlinks
    for e in doc.select(&sel("a[href]")) {
        let href = e.value().attr("href").unwrap();
        let nofollow = page_nofollow || e.value().attr("rel").unwrap_or("").to_lowercase().contains("nofollow");
        let ext = base.join(href.trim()).ok().map(|u| root_domain(u.host_str().unwrap_or("")) != root_domain(&hosts_internal)).unwrap_or(false);
        let follow = cfg.crawl_internal_links && (!nofollow || if ext { cfg.follow_external_nofollow } else { cfg.follow_internal_nofollow });
        if let Some(u) = add(p, href, follow) {
            p.outlinks += 1;
            let mut anchor = text(e);
            if anchor.is_empty() {
                if let Some(img) = e.select(&sel("img")).next() {
                    anchor = img.value().attr("alt").unwrap_or("").to_string();
                }
            }
            p.link_info.push(LinkInfo { target: normalize(&u), anchor, nofollow, kind: "Hyperlink".into(), position: position(e).into() });
        }
    }
    for e in doc.select(&sel("img")) {
        let alt = e.value().attr("alt");
        if alt.is_none() {
            p.img_no_alt_attr += 1;
        }
        let mut srcs: Vec<String> = e.value().attr("src").map(String::from).into_iter().collect();
        if cfg.extract_srcset {
            if let Some(ss) = e.value().attr("srcset") {
                srcs.extend(ss.split(',').filter_map(|c| c.split_whitespace().next()).map(String::from));
            }
        }
        for src in srcs {
            if let Some(u) = add(p, &src, cfg.crawl_images) {
                p.img_alts.push((normalize(&u), alt.map(|a| a.trim().chars().count()).unwrap_or(0)));
                p.link_info.push(LinkInfo { target: normalize(&u), anchor: alt.unwrap_or("").into(), nofollow: false, kind: "Image".into(), position: position(e).into() });
                if base.scheme() == "https" && u.scheme() == "http" {
                    p.mixed_content = true;
                }
            }
        }
    }
    for e in doc.select(&sel("link[rel=stylesheet i]")) {
        if let Some(h) = e.value().attr("href") { add(p, h, cfg.crawl_css); }
    }
    for e in doc.select(&sel("script[src]")) {
        add(p, e.value().attr("src").unwrap(), cfg.crawl_js);
    }
    for e in doc.select(&sel("iframe[src]")) {
        add(p, e.value().attr("src").unwrap(), cfg.crawl_iframes);
    }
    for e in doc.select(&sel("meta[http-equiv=refresh i]")) {
        if let Some(t) = e.value().attr("content").and_then(|c| c.split_once(';')).map(|x| x.1.trim().trim_start_matches("url=").trim_start_matches("URL=").to_string()) {
            if let Some(u) = add(p, &t, cfg.crawl_meta_refresh) { p.meta_refresh = normalize(&u); }
        }
    }
    p.html_lang = doc.select(&sel("html")).next().and_then(|e| e.value().attr("lang")).unwrap_or("").into();
    p.viewport = doc.select(&sel("meta[name=viewport i]")).next().is_some();
    for e in doc.select(&sel("link[rel=alternate i][hreflang]")) {
        if let (Some(l), Some(h)) = (e.value().attr("hreflang"), e.value().attr("href")) {
            if let Some(u) = add(p, h, cfg.crawl_hreflang) { p.hreflang.push((l.to_lowercase(), normalize(&u))); }
        }
    }
    if let Some(h) = doc.select(&sel("link[rel=amphtml i]")).next().and_then(|e| e.value().attr("href")) {
        p.amp_url = add(p, h, cfg.crawl_amp).map(|u| normalize(&u)).unwrap_or_default();
    }
    for (rel, is_next) in [("next", true), ("prev", false)] {
        if let Some(h) = doc.select(&sel(&format!("link[rel={rel} i]"))).next().and_then(|e| e.value().attr("href")) {
            if let Some(u) = add(p, h, cfg.crawl_pagination) {
                if is_next { p.rel_next = normalize(&u) } else { p.rel_prev = normalize(&u) }
            }
        }
    }
    if cfg.crawl_canonicals {
        for c in p.canonical.clone() { add(p, &c, true); }
    }
    p.sd_count = (cfg.ex_json_ld as usize) * doc.select(&sel("script[type='application/ld+json' i]")).count() + (cfg.ex_microdata as usize) * doc.select(&sel("[itemscope]")).count();
    p.forms = doc.select(&sel("form")).count();
    let meta = |key: &str| doc.select(&sel(&format!("meta[property='{key}' i], meta[name='{key}' i]"))).next().and_then(|e| e.value().attr("content")).unwrap_or("").trim().to_string();
    p.og_title = meta("og:title");
    p.og_desc = meta("og:description");
    p.og_image = meta("og:image");
    p.twitter_card = meta("twitter:card");
    p.heading_levels = doc.select(&sel("h1, h2, h3, h4, h5, h6")).filter_map(|e| e.value().name().strip_prefix('h').and_then(|n| n.parse().ok())).collect();
    {
        let ty = regex::Regex::new(r#""@type"\s*:\s*"([^"]+)""#).unwrap();
        let mut t: Vec<String> = vec![];
        for e in doc.select(&sel("script[type='application/ld+json' i]")) {
            for m in ty.captures_iter(&e.text().collect::<String>()) { if !t.contains(&m[1].to_string()) { t.push(m[1].to_string()); } }
        }
        for e in doc.select(&sel("[itemtype]")) {
            if let Some(x) = e.value().attr("itemtype").and_then(|v| v.rsplit('/').next()) { if !t.contains(&x.to_string()) { t.push(x.to_string()); } }
        }
        p.sd_types = t;
    }
    for e in doc.select(&sel("a[target=_blank i][href]")) {
        let rel = e.value().attr("rel").unwrap_or("").to_lowercase();
        let ext = base.join(e.value().attr("href").unwrap()).ok().map(|u| u.host_str().unwrap_or("") != host).unwrap_or(false);
        if ext && !rel.contains("noopener") && !rel.contains("noreferrer") {
            p.unsafe_cross_origin = true;
        }
    }
    p.form_on_http = base.scheme() == "http" && p.forms > 0;
    p.protocol_relative = doc.select(&sel("img[src], script[src], link[href]")).any(|e| e.value().attr("src").or(e.value().attr("href")).map(|v| v.starts_with("//")).unwrap_or(false));
    p.custom_search = rx.search.iter().map(|r| r.find_iter(html).count()).collect();
    p.custom_extract = rx
        .extract
        .iter()
        .map(|(css, re)| match (css, re) {
            (Some(s), _) => doc.select(s).map(text).collect::<Vec<_>>().join(" | "),
            (_, Some(r)) => r.captures(html).map(|c| c.get(1).or(c.get(0)).map(|m| m.as_str().to_string()).unwrap_or_default()).unwrap_or_default(),
            _ => String::new(),
        })
        .collect();
}

// Used by the URL Rewriting test box in settings.
pub fn preview_rewrite(cfg: &Config, raw: &str) -> String {
    rewrite(cfg, &build_rx(cfg), raw)
}

pub fn url_filter_verdict(cfg: &Config, raw: &str) -> String {
    let rx = build_rx(cfg);
    if rx.exclude.iter().any(|r| r.is_match(raw)) {
        "Excluded (matches an exclude pattern)".into()
    } else if !rx.include.is_empty() && !rx.include.iter().any(|r| r.is_match(raw)) {
        "Not crawled (does not match any include pattern)".into()
    } else {
        "Would be crawled".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(b64("user:pass"), "dXNlcjpwYXNz");
        assert_eq!(b64("ab"), "YWI=");
        assert_eq!(b64("a"), "YQ==");
    }

    #[test]
    fn robots_longest_match_wins() {
        let rules = parse_robots("User-agent: *\nDisallow: /private/\nAllow: /private/ok.html\nDisallow: /*.pdf$\n", "Tadpole Spider");
        assert!(!allowed(&rules, "/private/secret.html"));
        assert!(allowed(&rules, "/private/ok.html"));
        assert!(!allowed(&rules, "/files/a.pdf"));
        assert!(allowed(&rules, "/files/a.pdf?x=1"));
        assert!(allowed(&rules, "/public"));
    }

    #[test]
    fn robots_prefers_own_user_agent_group() {
        let rules = parse_robots("User-agent: tadpole\nDisallow: /a\nUser-agent: *\nDisallow: /b\n", "Tadpole Spider");
        assert!(!allowed(&rules, "/a"));
        assert!(allowed(&rules, "/b"));
    }

    #[test]
    fn url_rewriting_options() {
        let mut cfg = Config::default();
        cfg.remove_params = "utm_source\nfbclid".into();
        cfg.lowercase_urls = true;
        cfg.regex_replace = "/index\\.html => /".into();
        assert_eq!(preview_rewrite(&cfg, "https://Ex.com/Page/index.html?utm_source=a&keep=1#top"), "https://ex.com/page/?keep=1");
        cfg.remove_all_params = true;
        assert_eq!(preview_rewrite(&cfg, "https://ex.com/p?a=1&b=2"), "https://ex.com/p");
    }

    #[test]
    fn include_exclude_verdicts() {
        let mut cfg = Config::default();
        cfg.exclude = "/search/".into();
        assert!(url_filter_verdict(&cfg, "https://ex.com/search/x").starts_with("Excluded"));
        cfg.include = "/blog/".into();
        assert!(url_filter_verdict(&cfg, "https://ex.com/shop/").starts_with("Not crawled"));
        assert_eq!(url_filter_verdict(&cfg, "https://ex.com/blog/a"), "Would be crawled");
    }

    #[test]
    fn simhash_of_similar_text_is_close() {
        let sh = Arc::new(Mutex::new(Shared { host: "ex.com".into(), ..Default::default() }));
        let cfg = Config::default();
        let rx = build_rx(&cfg);
        let base = url::Url::parse("https://ex.com/").unwrap();
        let text = "the quick brown fox jumps over the lazy dog ".repeat(20);
        let mk = |extra: &str| {
            let mut p = Page::default();
            parse_html(&mut p, &base, &format!("<html><body><p>{text}{extra}</p></body></html>"), &cfg, &rx, &sh);
            p
        };
        let (a, b) = (mk(""), mk(" tiny change"));
        assert!((a.near_hash ^ b.near_hash).count_ones() < 8);
        assert_eq!(a.text_hash, mk("").text_hash);
    }
}
