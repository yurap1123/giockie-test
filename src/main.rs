mod app; // ← src/app.rs を読み込む宣言（C++の #include に相当）

use app::GiockieTestApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_title("giockie-test (Rust + wgpu)"),
        ..Default::default()
    };

    eframe::run_native(
        "giockie-test",
        options,
        Box::new(|_cc| Ok(Box::new(GiockieTestApp::default()))),
    )
}