#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use defisit_harian::app::{setup_fonts, DefisitApp};
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 620.0])
            .with_min_inner_size([390.0, 560.0])
            .with_title("Defisit Harian"),
        ..Default::default()
    };
    eframe::run_native(
        "Defisit Harian",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(DefisitApp::new()))
        }),
    )
}