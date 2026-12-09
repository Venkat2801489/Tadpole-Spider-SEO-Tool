use crate::checks::Limits;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomSearch {
    pub name: String,
    pub pattern: String, // regex
    pub contains: bool,  // true: flag pages that contain it; false: pages that do not
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomExtract {
    pub name: String,
    pub css: bool, // true = CSSPath, false = Regex (first capture group)
    pub expr: String,
}

// Options mirror the original's Configuration dialogs (labels from its translations file).
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    // Spider > Crawl
    pub crawl_images: bool,
    pub crawl_css: bool,
    pub crawl_js: bool,
    pub crawl_internal_links: bool,
    pub crawl_external_links: bool,
    pub crawl_canonicals: bool,
    pub crawl_pagination: bool,
    pub crawl_hreflang: bool,
    pub crawl_amp: bool,
    pub crawl_meta_refresh: bool,
    pub crawl_iframes: bool,
    pub check_links_outside_folder: bool,
    pub crawl_outside_folder: bool,
    pub crawl_all_subdomains: bool,
    pub follow_internal_nofollow: bool,
    pub follow_external_nofollow: bool,
    pub crawl_linked_sitemaps: bool,
    pub auto_discover_sitemaps: bool,
    pub sitemap_urls: String,
    // Spider > Extraction (which extra columns are kept/shown)
    pub ex_meta_keywords: bool,
    pub ex_readability: bool,
    pub ex_text_ratio: bool,
    pub ex_hash: bool,
    pub ex_forms: bool,
    pub ex_last_modified: bool,
    pub ex_http_headers: bool,
    pub ex_json_ld: bool,
    pub ex_microdata: bool,
    // Spider > Limits
    pub limit_total: bool,
    pub max_urls: usize,
    pub limit_depth: bool,
    pub max_depth: u32,
    pub limit_per_depth: bool,
    pub max_per_depth: usize,
    pub limit_folder_depth: bool,
    pub max_folder_depth: usize,
    pub limit_query_strings: bool,
    pub max_query_strings: usize,
    pub max_redirects: usize,
    pub limit_url_length: bool,
    pub max_url_length: usize,
    pub max_links_per_url: usize,
    pub max_page_kb: u64,
    // Spider > Advanced
    pub ignore_non_indexable_for_issues: bool,
    pub ignore_paginated_for_duplicates: bool,
    pub always_follow_redirects: bool,
    pub always_follow_canonicals: bool,
    pub respect_noindex: bool,
    pub respect_canonical: bool,
    pub respect_hsts: bool,
    pub extract_srcset: bool,
    pub crawl_fragments: bool,
    pub timeout_s: u64,
    pub retries_5xx: usize,
    // Spider > Preferences
    pub prefs: Limits,
    // Content
    pub content_exclude: String, // CSS selectors excluded from the content area
    pub only_indexable_duplicates: bool,
    pub near_duplicates: bool,
    pub near_threshold: u32,
    // Speed
    pub threads: usize,
    pub limit_rate: bool,
    pub max_rate: f32,
    // User-Agent / headers
    pub user_agent: String,
    pub robots_user_agent: String,
    pub custom_headers: String,
    // Include / exclude / rewriting / CDN
    pub include: String,
    pub exclude: String,
    pub remove_all_params: bool,
    pub remove_params: String,
    pub lowercase_urls: bool,
    pub regex_replace: String, // lines: pattern => replacement
    pub cdns: String,
    // robots.txt
    pub robots_mode: u8, // 0 respect, 1 ignore, 2 ignore but report
    pub show_internal_blocked: bool,
    pub show_external_blocked: bool,
    pub custom_robots: String,
    // Authentication, proxy
    pub auth_user: String,
    pub auth_pass: String,
    pub proxy: String,
    // Custom
    pub searches: Vec<CustomSearch>,
    pub extractions: Vec<CustomExtract>,
    // Mode (not saved as a config choice by the original, kept for the crawl)
    #[serde(skip)]
    pub list_mode: bool,
}

impl Default for Config {
    // Defaults come from SpiderConfig.<init> where found (threads 5, timeout 20 s, 10 redirects, 2000 URL length,
    // 5 folders, 10000 links, 50 MB page); the rest follow the original's documented defaults (estimated).
    fn default() -> Self {
        Self {
            crawl_images: true, crawl_css: true, crawl_js: true, crawl_internal_links: true, crawl_external_links: true,
            crawl_canonicals: true, crawl_pagination: true, crawl_hreflang: true, crawl_amp: true, crawl_meta_refresh: true,
            crawl_iframes: true, check_links_outside_folder: true, crawl_outside_folder: false, crawl_all_subdomains: false,
            follow_internal_nofollow: false, follow_external_nofollow: false, crawl_linked_sitemaps: false,
            auto_discover_sitemaps: true, sitemap_urls: String::new(),
            ex_meta_keywords: false, ex_readability: false, ex_text_ratio: false, ex_hash: false, ex_forms: false,
            ex_last_modified: false, ex_http_headers: false, ex_json_ld: true, ex_microdata: true,
            limit_total: true, max_urls: 5_000_000, limit_depth: false, max_depth: 10, limit_per_depth: false, max_per_depth: 1000,
            limit_folder_depth: false, max_folder_depth: 5, limit_query_strings: false, max_query_strings: 2, max_redirects: 10,
            limit_url_length: false, max_url_length: 2000, max_links_per_url: 10000, max_page_kb: 50_000,
            ignore_non_indexable_for_issues: false, ignore_paginated_for_duplicates: true, always_follow_redirects: false,
            always_follow_canonicals: false, respect_noindex: false, respect_canonical: false, respect_hsts: true,
            extract_srcset: true, crawl_fragments: false, timeout_s: 20, retries_5xx: 0,
            prefs: Limits::default(),
            content_exclude: "nav, footer".into(), only_indexable_duplicates: false, near_duplicates: false, near_threshold: 90,
            threads: 5, limit_rate: false, max_rate: 2.0,
            user_agent: "Tadpole Spider/1.0".into(), robots_user_agent: "Tadpole Spider".into(), custom_headers: String::new(),
            include: String::new(), exclude: String::new(), remove_all_params: false, remove_params: String::new(),
            lowercase_urls: false, regex_replace: String::new(), cdns: String::new(),
            robots_mode: 0, show_internal_blocked: true, show_external_blocked: false, custom_robots: String::new(),
            auth_user: String::new(), auth_pass: String::new(), proxy: String::new(),
            searches: vec![], extractions: vec![], list_mode: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Checks that the app's real defaults equal the values written in mechanics.json.
    #[test]
    fn defaults_match_the_mechanics_sheet() {
        let sheet: serde_json::Value = serde_json::from_str(include_str!("../mechanics.json")).unwrap();
        let get = |name: &str| sheet["values"].as_array().unwrap().iter().find(|v| v["name"] == name).unwrap_or_else(|| panic!("missing {name}"))["value"].as_f64().unwrap();
        let (c, l) = (Config::default(), Limits::default());
        let cases: Vec<(&str, f64)> = vec![
            ("title min characters", l.title_min_chars as f64), ("title max characters", l.title_chars as f64),
            ("title min pixels", l.title_min_px as f64), ("title max pixels", l.title_px as f64),
            ("meta description min characters", l.desc_min_chars as f64), ("meta description max characters", l.desc_chars as f64),
            ("meta description min pixels", l.desc_min_px as f64), ("meta description max pixels", l.desc_px as f64),
            ("max URL length", l.url_chars as f64), ("max H1 length", l.h_chars as f64), ("max H2 length", l.h_chars as f64),
            ("max image size", l.img_kb as f64), ("max image alt length", l.alt_chars as f64),
            ("max threads", c.threads as f64), ("response timeout", c.timeout_s as f64), ("max redirects", c.max_redirects as f64),
            ("max links per URL", c.max_links_per_url as f64), ("max page size", (c.max_page_kb * 1000) as f64),
            ("crawl total limit", c.max_urls as f64), ("pixels per character", crate::checks::PX_PER_CHAR as f64),
        ];
        for (name, actual) in cases {
            assert!((get(name) - actual).abs() < 1e-3, "{name}: sheet {} vs app {actual}", get(name));
        }
    }
}
