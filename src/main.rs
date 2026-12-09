mod checks;
mod config;
mod crawler;
mod exports;
mod icon;
mod menus;
mod storage;
mod tips;
mod vis;
mod ui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let shot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1).cloned());
    if let Some(path) = args.iter().position(|a| a == "--icon-png").and_then(|i| args.get(i + 1)) {
        let _ = image::save_buffer(path, &icon::rgba(512), 512, 512, image::ColorType::Rgba8);
        return Ok(());
    }
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned());
    let (crawl, tab) = (arg("--crawl"), arg("--tab"));
    let mut vp = eframe::egui::ViewportBuilder::default()
        .with_title("Tadpole Spider")
        .with_icon(std::sync::Arc::new(eframe::egui::IconData { rgba: icon::rgba(256), width: 256, height: 256 }))
        .with_inner_size([1280.0, 760.0]);
    if shot.is_some() || arg("--selftest").is_some() {
        vp = vp.with_active(false);
        #[cfg(target_os = "windows")]
        {
            vp = vp.with_window_level(eframe::egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut opts = eframe::NativeOptions { viewport: vp, ..Default::default() };
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        opts.event_loop_builder = Some(Box::new(|b| {
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native("Tadpole Spider", opts, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, shot, crawl.clone(), tab.clone())))))
}
