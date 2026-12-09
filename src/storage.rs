use crate::config::Config;
use crate::crawler::Page;
use crate::ui::App;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

fn dir() -> PathBuf {
    let d = std::env::var("HOME").map(|h| PathBuf::from(h).join(".tadpole-spider")).unwrap_or_else(|_| PathBuf::from(".tadpole-spider"));
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn load_default_config() -> Config {
    std::fs::read_to_string(dir().join("default-config.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
pub fn load_recent() -> Vec<String> {
    std::fs::read_to_string(dir().join("recent.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

#[derive(Serialize, Deserialize)]
struct CrawlFile {
    version: u32,
    host: String,
    pages: Vec<Page>,
    sitemap: Vec<String>,
    inlinks: HashMap<String, usize>,
    config: Config,
}

pub struct Compare {
    pub rows: Vec<(String, String, String, String)>, // category, url, previous, current
    pub cat: usize,
}
pub const CATS: [&str; 7] = ["New URLs", "Removed URLs", "Status Code Changed", "Indexability Changed", "Page Title Changed", "Meta Description Changed", "H1 Changed"];

impl App {
    fn remember(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(10);
        let _ = std::fs::write(dir().join("recent.json"), serde_json::to_string(&self.recent).unwrap_or_default());
    }

    pub fn clear_recent(&mut self) {
        self.recent.clear();
        let _ = std::fs::write(dir().join("recent.json"), "[]");
    }

    pub fn save_crawl(&mut self, as_new: bool) {
        let path = match (&self.save_path, as_new) {
            (Some(p), false) => PathBuf::from(p),
            _ if self.out_dir.is_some() => self.out_dir.clone().unwrap().join("selftest.tadpole"),
            _ => match rfd::FileDialog::new().set_file_name("crawl.tadpole").add_filter("Tadpole crawl", &["tadpole"]).save_file() { Some(p) => p, None => return },
        };
        let f = CrawlFile { version: 1, host: self.host.clone(), pages: self.pages.clone(), sitemap: self.sitemap.clone(), inlinks: self.inl.clone(), config: self.cfg.clone() };
        self.msg = match serde_json::to_string(&f).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string())) {
            Ok(_) => format!("Saved crawl to {}", path.display()),
            Err(e) => format!("Save failed: {e}"),
        };
        self.msg_path = Some(path.clone());
        self.save_path = Some(path.to_string_lossy().into());
        self.remember(&path.to_string_lossy());
    }

    fn read_crawl(path: &str) -> Result<CrawlFile, String> {
        serde_json::from_str(&std::fs::read_to_string(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }

    pub fn open_crawl(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Tadpole crawl", &["tadpole"]).pick_file() {
            self.open_path(&p.to_string_lossy());
        }
    }

    pub fn open_path(&mut self, path: &str) {
        match Self::read_crawl(path) {
            Ok(f) => {
                self.reset();
                self.pages = f.pages;
                self.sitemap = f.sitemap;
                self.inl = f.inlinks;
                self.host = f.host.clone();
                self.cfg = f.config;
                self.url = format!("https://{}/", f.host);
                self.save_path = Some(path.to_string());
                self.msg = format!("Opened {} ({} URLs)", path, self.pages.len());
                self.dirty = true;
                self.remember(path);
            }
            Err(e) => self.msg = format!("Could not open crawl: {e}"),
        }
    }

    pub fn save_config_as(&mut self) {
        if let Some(p) = rfd::FileDialog::new().set_file_name("config.tspcfg").save_file() {
            self.msg = match serde_json::to_string_pretty(&self.cfg).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&p, t).map_err(|e| e.to_string())) { Ok(_) => format!("Saved configuration to {}", p.display()), Err(e) => e };
        }
    }

    pub fn load_config(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Tadpole configuration", &["tspcfg", "json"]).pick_file() {
            self.msg = match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Config>(&t).map_err(|e| e.to_string())) {
                Ok(c) => { self.cfg = c; self.dirty = true; format!("Loaded configuration from {}", p.display()) }
                Err(e) => format!("Could not load configuration: {e}"),
            };
        }
    }

    pub fn save_default_config(&mut self) {
        self.msg = match serde_json::to_string_pretty(&self.cfg).map_err(|e| e.to_string()).and_then(|t| std::fs::write(dir().join("default-config.json"), t).map_err(|e| e.to_string())) {
            Ok(_) => "Saved current configuration as default".into(),
            Err(e) => e,
        };
    }

    pub fn clear_default_config(&mut self) {
        let _ = std::fs::remove_file(dir().join("default-config.json"));
        self.cfg = Config::default();
        self.dirty = true;
        self.msg = "Default configuration cleared".into();
    }

    // Mode > Compare: choose a previous crawl and list what changed against the current one.
    pub fn compare_with(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("Tadpole crawl", &["tadpole"]).pick_file() else { return };
        self.compare_path(p);
    }

    pub fn compare_path(&mut self, p: PathBuf) {
        let old = match Self::read_crawl(&p.to_string_lossy()) { Ok(f) => f.pages, Err(e) => { self.msg = format!("Could not open crawl: {e}"); return; } };
        let om: HashMap<&str, &Page> = old.iter().map(|p| (p.url.as_str(), p)).collect();
        let nm: HashMap<&str, &Page> = self.pages.iter().map(|p| (p.url.as_str(), p)).collect();
        let mut rows = vec![];
        let row = |c: usize, u: &str, a: String, b: String| (CATS[c].to_string(), u.to_string(), a, b);
        for p in &self.pages {
            match om.get(p.url.as_str()) {
                None => rows.push(row(0, &p.url, String::new(), p.status_code.to_string())),
                Some(o) => {
                    if o.status_code != p.status_code { rows.push(row(2, &p.url, o.status_code.to_string(), p.status_code.to_string())); }
                    if o.indexability != p.indexability { rows.push(row(3, &p.url, o.indexability.clone(), p.indexability.clone())); }
                    if o.title != p.title { rows.push(row(4, &p.url, o.title.clone(), p.title.clone())); }
                    if o.desc != p.desc { rows.push(row(5, &p.url, o.desc.clone(), p.desc.clone())); }
                    if o.h1 != p.h1 { rows.push(row(6, &p.url, o.h1.join(" | "), p.h1.join(" | "))); }
                }
            }
        }
        for o in &old {
            if !nm.contains_key(o.url.as_str()) { rows.push(row(1, &o.url, o.status_code.to_string(), String::new())); }
        }
        self.msg = format!("Compared with {}: {} differences", p.display(), rows.len());
        self.compare = Some(Compare { rows, cat: 0 });
    }
}
