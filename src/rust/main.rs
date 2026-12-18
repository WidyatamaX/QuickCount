#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod chart_ui;
mod modal;
mod widgets;

use eframe::egui;
use egui::{FontData, FontDefinitions, FontFamily};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 920.0])
            .with_min_inner_size([380.0, 640.0])
            .with_title("Defisit Harian"),
        ..Default::default()
    };
    eframe::run_native(
        "Defisit Harian",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::DefisitApp::new()))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let proportional_defaults = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut bold_list = proportional_defaults;

    // Use Windows built-ins when present; egui defaults stay as fallback.
    let candidates: &[(&str, &[&str])] = &[
        ("segoe", &["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf"]),
        (
            "segoe-bold",
            &[
                "C:\\Windows\\Fonts\\segoeuib.ttf",
                "C:\\Windows\\Fonts\\seguisb.ttf",
                "C:\\Windows\\Fonts\\arialbd.ttf",
            ],
        ),
        ("mono", &["C:\\Windows\\Fonts\\consola.ttf", "C:\\Windows\\Fonts\\lucon.ttf"]),
    ];
    for (name, paths) in candidates {
        if let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
            fonts
                .font_data
                .insert((*name).to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
        }
    }
    if fonts.font_data.contains_key("segoe") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".to_owned());
    }
    if fonts.font_data.contains_key("segoe-bold") {
        bold_list.insert(0, "segoe-bold".to_owned());
    }
    fonts.families.insert(FontFamily::Name("bold".into()), bold_list);
    if fonts.font_data.contains_key("mono") {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "mono".to_owned());
    }
    ctx.set_fonts(fonts);
}
