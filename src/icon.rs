// Draws the app icon in code: a green rounded square with a white tadpole. Used for the window/dock icon,
// the clickable logo in the toolbar, and `--icon-png <file>`.

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Distance from p to the segment a-b, minus a radius that tapers from ra to rb along it.
fn tapered(p: (f32, f32), a: (f32, f32), b: (f32, f32), ra: f32, rb: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt() - (ra + (rb - ra) * t)
}

pub fn rgba(size: usize) -> Vec<u8> {
    let s = size as f32;
    // tail: a wavy tapered line from the head to the right
    let tail: Vec<(f32, f32)> = (0..=16).map(|i| {
        let t = i as f32 / 16.0;
        (0.46 + 0.40 * t, 0.55 + 0.075 * (t * std::f32::consts::TAU * 0.95).sin() * t.sqrt())
    }).collect();
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let p = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            // rounded square background (signed distance), anti-aliased
            let q = ((p.0 - 0.5).abs() - 0.5 + 0.22, (p.1 - 0.5).abs() - 0.5 + 0.22);
            let d_bg = (q.0.max(0.0).powi(2) + q.1.max(0.0).powi(2)).sqrt() + q.0.max(q.1).min(0.0) - 0.22;
            let a_bg = 1.0 - smooth(-1.0 / s, 1.0 / s, d_bg);
            if a_bg <= 0.0 { continue; }
            // vertical gradient
            let g = p.1;
            let mut c = [110.0 - 70.0 * g, 195.0 - 90.0 * g, 70.0 - 40.0 * g];
            // soft light spot top-left
            let glow = (1.0 - ((p.0 - 0.3).powi(2) + (p.1 - 0.2).powi(2)).sqrt() * 2.2).clamp(0.0, 1.0) * 35.0;
            for v in c.iter_mut() { *v = (*v + glow).min(255.0); }
            // white tadpole: head + tail
            let mut d = ((p.0 - 0.36).powi(2) + (p.1 - 0.52).powi(2)).sqrt() - 0.20;
            for w in tail.windows(2) {
                let k = (w[0].0 - 0.46) / 0.40;
                d = d.min(tapered(p, w[0], w[1], 0.075 * (1.0 - k) + 0.012, 0.075 * (1.0 - (w[1].0 - 0.46) / 0.40) + 0.012));
            }
            let a_fish = 1.0 - smooth(-1.0 / s, 1.0 / s, d);
            for v in c.iter_mut() { *v = *v * (1.0 - a_fish) + 255.0 * a_fish; }
            // eye
            let de = ((p.0 - 0.31).powi(2) + (p.1 - 0.46).powi(2)).sqrt() - 0.045;
            let a_eye = 1.0 - smooth(-1.0 / s, 1.0 / s, de);
            let eye = [30.0, 80.0, 25.0];
            for i in 0..3 { c[i] = c[i] * (1.0 - a_eye) + eye[i] * a_eye; }
            let dh = ((p.0 - 0.30).powi(2) + (p.1 - 0.445).powi(2)).sqrt() - 0.013;
            let a_h = 1.0 - smooth(-1.0 / s, 1.0 / s, dh);
            for v in c.iter_mut() { *v = *v * (1.0 - a_h) + 255.0 * a_h; }
            let i = (y * size + x) * 4;
            out[i] = c[0] as u8;
            out[i + 1] = c[1] as u8;
            out[i + 2] = c[2] as u8;
            out[i + 3] = (a_bg * 255.0) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_has_transparent_corner_and_green_body() {
        let px = super::rgba(64);
        assert_eq!(px[3], 0); // top-left corner is transparent (rounded)
        let mid = (32 * 64 + 8) * 4; // left-middle: inside the square, outside the fish
        assert_eq!(px[mid + 3], 255);
        assert!(px[mid + 1] > px[mid] && px[mid + 1] > px[mid + 2]); // green dominates
    }
}
