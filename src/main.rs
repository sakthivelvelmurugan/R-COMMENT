#![windows_subsystem = "windows"]

mod app;
mod api;
mod model;
mod config;

use app::CodeCommenterApp;
use eframe::egui;
use std::path::PathBuf;

fn asset_paths() -> Vec<PathBuf> {
    let mut paths = vec![
        PathBuf::from("assets/rc.jpg"),
        PathBuf::from("./assets/rc.jpg"),
        PathBuf::from("../assets/rc.jpg"),
        PathBuf::from("../../assets/rc.jpg"),
    ];

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            paths.push(exe_dir.join("assets/rc.jpg"));
            paths.push(exe_dir.join("../assets/rc.jpg"));
            paths.push(exe_dir.join("../../assets/rc.jpg"));
        }
    }

    paths
}

fn load_icon() -> Option<egui::IconData> {
    for path in asset_paths() {
        if let Ok(image_data) = image::open(&path) {
            let image_rgba = image_data.into_rgba8();
            let (width, height) = image_rgba.dimensions();
            return Some(egui::IconData {
                rgba: image_rgba.into_raw(),
                width,
                height,
            });
        }
    }

    eprintln!("Warning: Could not load icon from assets/rc.jpg");
    None
}

fn main() -> eframe::Result<()> {
    let icon = load_icon();
    
    // Try to load API key from config, or use empty string if not set
    let initial_api_key = config::load_api_key().unwrap_or(None).unwrap_or_default();
    
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("R-COMMENT")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([900.0, 600.0]);
    
    if let Some(icon_data) = icon {
        viewport = viewport.with_icon(icon_data);
    }
    
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "R-COMMENT",
        options,
        Box::new(move |_cc| {
            Box::new(CodeCommenterApp::new(initial_api_key))
        }),
    )
}