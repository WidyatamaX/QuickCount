pub mod app;
pub mod backup;
pub mod chart_ui;
pub mod charts;
pub mod finance;
pub mod format;
pub mod modal;
pub mod storage;
pub mod types;
pub mod widgets;

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        storage::set_data_dir(path);
    }
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Defisit Harian",
        options,
        Box::new(|cc| {
            app::setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::DefisitApp::new()))
        }),
    );
}