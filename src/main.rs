#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod hotkey;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([240.0, 94.0])
            .with_resizable(false)
            .with_always_on_top()
            .with_title("Cliq")
            .with_app_id("cliq")
            .with_icon(window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Cliq",
        options,
        Box::new(|_cc| Ok(Box::new(app::CliqApp::new()))),
    )
}

fn window_icon() -> egui::IconData {
    #[cfg(target_os = "macos")]
    if is_app_bundle() {
        return egui::IconData::default();
    }

    #[cfg(target_os = "macos")]
    let bytes: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon.png"));

    #[cfg(not(target_os = "macos"))]
    let bytes: &[u8] = include_bytes!("../assets/icon.png");

    eframe::icon_data::from_png_bytes(bytes).unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn is_app_bundle() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let macos = exe.parent()?;
            let contents = macos.parent()?;
            let bundle = contents.parent()?;
            Some(
                macos.file_name()? == "MacOS"
                    && contents.file_name()? == "Contents"
                    && bundle.extension()? == "app",
            )
        })
        .unwrap_or(false)
}
