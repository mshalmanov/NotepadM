// Точка входа. В Java-версии было два класса (`MainForm` + `Launcher`) из-за
// ограничения JDK-лаунчера на классы, наследующие `javafx.application.Application`
// без module-path — в Rust/eframe этого ограничения нет, поэтому один `main()`.

// Windows-бинарники Rust по умолчанию линкуются с subsystem `console`, из-за
// чего перед GUI-окном мелькает окно cmd. В debug оставляем консоль (видны
// println!/dbg!), в release переключаемся на `windows`, чтобы она не показывалась.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod colors;
mod syntax;
mod tab;
mod text_utils;

use app::NotepadMApp;

fn load_icon() -> egui::IconData {
    let bytes = include_bytes!("../assets/NotepadM-256.png");
    let image = image::load_from_memory(bytes).expect("valid icon PNG").into_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Notepad",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(NotepadMApp::new()))
        }),
    )
}
