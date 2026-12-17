mod commands;
mod document;
mod export;
mod io;
mod objects;
mod osk;
mod theme;
mod ui;
mod widgets;
pub use eframe;

pub fn run(mut options: eframe::NativeOptions) -> eframe::Result {
    options.viewport = options.viewport.with_inner_size([1100.0, 750.0]);
    eframe::run_native("Mihbara", options, Box::new(|cc| Ok(Box::new(ui::App::new(cc)))))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: eframe::winit::platform::android::activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        let _ = io::DATA_DIR.set(dir);
    }
    let _ = run(eframe::NativeOptions { android_app: Some(app), ..Default::default() });
}
