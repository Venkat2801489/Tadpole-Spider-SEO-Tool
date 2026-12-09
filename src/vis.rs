use crate::ui::{App, GREEN, GREY};
use eframe::egui::{self, Color32, RichText, Sense, Stroke};
use std::collections::HashMap;

pub const KINDS: [&str; 6] = [
    "Crawl Tree Graph",
    "Directory Tree Graph",
    "Force-Directed Crawl Diagram",
    "Force-Directed Directory Tree Diagram",
    "Inlink Anchor Text Word Cloud",
    "Body Text Word Cloud",
];

struct Node {
    label: String,
    color: Color32,
    size: f32,
    pos: egui::Vec2, // 0..1
}

pub struct Vis {
    pub kind: usize,
    nodes: Vec<Node>,
    edges: Vec<(usize, usize)>,
    words: Vec<(String, u32)>,
}

fn depth_color(d: usize) -> Color32 {
    [Color32::from_rgb(40, 100, 24), Color32::from_rgb(76, 154, 42), Color32::from_rgb(140, 190, 60), Color32::from_rgb(214, 170, 30), Color32::from_rgb(214, 120, 20), Color32::from_rgb(200, 60, 50)][d.min(5)]
}

// Layers by depth, evenly spread left to right.
fn layered(layers: &[usize], nodes: &mut [Node]) {
    let max_l = layers.iter().copied().max().unwrap_or(0) as f32 + 1.0;
    let mut per: HashMap<usize, usize> = HashMap::new();
    for l in layers { *per.entry(*l).or_insert(0) += 1; }
    let mut seen: HashMap<usize, usize> = HashMap::new();
    for (n, l) in nodes.iter_mut().zip(layers) {
        let k = seen.entry(*l).or_insert(0);
        n.pos = egui::vec2((*k as f32 + 0.5) / per[l] as f32, (*l as f32 + 0.5) / max_l);
        *k += 1;
    }
}

// Simple spring/repulsion simulation, run to rest once.
fn force(nodes: &mut [Node], edges: &[(usize, usize)]) {
    let n = nodes.len();
    for (i, nd) in nodes.iter_mut().enumerate() {
        let a = i as f32 * 2.399;
        let r = 0.1 + 0.4 * (i as f32 / n.max(1) as f32);
        nd.pos = egui::vec2(0.5 + r * a.cos(), 0.5 + r * a.sin());
    }
    for _ in 0..250 {
        let mut f = vec![egui::Vec2::ZERO; n];
        for i in 0..n {
            for j in i + 1..n {
                let d = nodes[i].pos - nodes[j].pos;
                let l = d.length().max(0.01);
                let rep = d / l * (0.0009 / (l * l));
                f[i] += rep;
                f[j] -= rep;
            }
        }
        for (a, b) in edges {
            let d = nodes[*b].pos - nodes[*a].pos;
            let pull = d * 0.08;
            f[*a] += pull;
            f[*b] -= pull;
        }
        for i in 0..n {
            f[i] += (egui::vec2(0.5, 0.5) - nodes[i].pos) * 0.02;
            let step = if f[i].length() > 0.03 { f[i].normalized() * 0.03 } else { f[i] };
            nodes[i].pos += step;
            nodes[i].pos = nodes[i].pos.clamp(egui::vec2(0.03, 0.03), egui::vec2(0.97, 0.97));
        }
    }
}

impl App {
    pub fn open_vis(&mut self, kind: usize) {
        let mut v = Vis { kind, nodes: vec![], edges: vec![], words: vec![] };
        let mut layers = vec![];
        match kind {
            0 | 2 => {
                let mut pages: Vec<&crate::crawler::Page> = self.pages.iter().filter(|p| p.internal && p.kind == "HTML").collect();
                pages.sort_by_key(|p| p.depth);
                pages.truncate(300);
                let idx: HashMap<&str, usize> = pages.iter().enumerate().map(|(i, p)| (p.url.as_str(), i)).collect();
                let mut has_parent = vec![false; pages.len()];
                for (i, p) in pages.iter().enumerate() {
                    for l in &p.links {
                        if let Some(&j) = idx.get(l.as_str()) {
                            if !has_parent[j] && pages[j].depth == p.depth + 1 { has_parent[j] = true; v.edges.push((i, j)); }
                        }
                    }
                    let c = match p.status_code { 200..=299 => depth_color(p.depth as usize), 300..=399 => Color32::from_rgb(214, 120, 20), _ => Color32::from_rgb(200, 50, 50) };
                    v.nodes.push(Node { label: p.url.clone(), color: c, size: 5.0 + (self.inl.get(&p.url).copied().unwrap_or(0) as f32).sqrt().min(8.0), pos: egui::Vec2::ZERO });
                    layers.push(p.depth as usize);
                }
            }
            1 | 3 => {
                let mut idx: HashMap<String, usize> = HashMap::new();
                let mut counts: Vec<usize> = vec![];
                for p in self.pages.iter().filter(|p| p.internal && p.kind == "HTML") {
                    let path = url::Url::parse(&p.url).map(|u| u.path().to_string()).unwrap_or_default();
                    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
                    let mut prefix = String::from("/");
                    let mut parent: Option<usize> = None;
                    for d in 0..=segs.len().min(5) {
                        if d > 0 { prefix = format!("{}{}/", prefix, segs[d - 1]); }
                        let id = *idx.entry(prefix.clone()).or_insert_with(|| {
                            v.nodes.push(Node { label: prefix.clone(), color: depth_color(d), size: 5.0, pos: egui::Vec2::ZERO });
                            layers.push(d);
                            counts.push(0);
                            v.nodes.len() - 1
                        });
                        counts[id] += 1;
                        if let Some(pr) = parent { if !v.edges.contains(&(pr, id)) { v.edges.push((pr, id)); } }
                        parent = Some(id);
                    }
                }
                for (n, c) in v.nodes.iter_mut().zip(&counts) { n.size = 4.0 + (*c as f32).sqrt() * 2.0; n.label = format!("{}  ({} URLs)", n.label, c); }
                v.nodes.truncate(400);
                layers.truncate(400);
                v.edges.retain(|(a, b)| *a < 400 && *b < 400);
            }
            4 => {
                let mut m: HashMap<String, u32> = HashMap::new();
                for p in &self.pages {
                    for l in p.link_info.iter().filter(|l| l.kind == "Hyperlink" && !l.nofollow) {
                        for w in l.anchor.split_whitespace() {
                            let w: String = w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
                            if w.chars().count() >= 3 { *m.entry(w).or_insert(0) += 1; }
                        }
                    }
                }
                let mut w: Vec<_> = m.into_iter().collect();
                w.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                v.words = w.into_iter().take(70).collect();
            }
            _ => {
                let mut m: HashMap<String, u32> = HashMap::new();
                for p in &self.pages { for (w, c) in &p.top_words { *m.entry(w.clone()).or_insert(0) += c; } }
                let mut w: Vec<_> = m.into_iter().collect();
                w.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                v.words = w.into_iter().take(70).collect();
            }
        }
        if matches!(kind, 0 | 1) { layered(&layers, &mut v.nodes); } else if matches!(kind, 2 | 3) { force(&mut v.nodes, &v.edges); }
        self.vis = Some(v);
    }

    pub fn show_vis(&mut self, ctx: &egui::Context) {
        let Some(v) = &self.vis else { return };
        let mut open = true;
        egui::Window::new(KINDS[v.kind]).open(&mut open).default_size([900.0, 620.0]).show(ctx, |ui| {
            if v.kind >= 4 {
                if v.words.is_empty() { ui.weak("No words yet - crawl a site first."); return; }
                let max = v.words[0].1.max(1) as f32;
                let pal = [Color32::from_rgb(76, 154, 42), Color32::from_rgb(40, 110, 190), Color32::from_rgb(214, 120, 20), Color32::from_rgb(150, 70, 160), Color32::from_rgb(200, 50, 50), Color32::from_rgb(30, 140, 140)];
                let mut order: Vec<usize> = (0..v.words.len()).collect();
                order.sort_by_key(|i| (i * 7919) % 101);
                ui.horizontal_wrapped(|ui| {
                    for i in order {
                        let (w, c) = &v.words[i];
                        ui.label(RichText::new(w).size(12.0 + 38.0 * (*c as f32 / max)).color(pal[i % pal.len()])).on_hover_text(format!("{c} occurrences"));
                    }
                });
                return;
            }
            if v.nodes.is_empty() { ui.weak("No pages yet - crawl a site first."); return; }
            let (resp, painter) = ui.allocate_painter(ui.available_size().max(egui::vec2(600.0, 400.0)), Sense::hover());
            let r = resp.rect.shrink(16.0);
            let at = |p: egui::Vec2| egui::pos2(r.left() + p.x * r.width(), r.top() + p.y * r.height());
            for (a, b) in &v.edges {
                painter.line_segment([at(v.nodes[*a].pos), at(v.nodes[*b].pos)], Stroke::new(1.0_f32, Color32::from_gray(180)));
            }
            let mut hover = None;
            let mp = resp.hover_pos();
            for n in &v.nodes {
                let p = at(n.pos);
                painter.circle_filled(p, n.size, n.color);
                if mp.map(|m| m.distance(p) < n.size + 3.0).unwrap_or(false) { hover = Some((p, n.label.clone())); }
            }
            if let Some((p, l)) = hover {
                let g = painter.layout_no_wrap(l, egui::FontId::proportional(13.0), Color32::BLACK);
                let rect = egui::Rect::from_min_size(p + egui::vec2(10.0, -22.0), g.size() + egui::vec2(10.0, 6.0));
                painter.rect_filled(rect, 4.0, Color32::from_rgb(255, 250, 200));
                painter.galley(rect.min + egui::vec2(5.0, 3.0), g, Color32::BLACK);
            }
            painter.text(resp.rect.left_top() + egui::vec2(8.0, 4.0), egui::Align2::LEFT_TOP, format!("{} nodes - hover a node for its address", v.nodes.len()), egui::FontId::proportional(12.0), GREY);
            let _ = GREEN;
        });
        if !open { self.vis = None; }
    }
}
