use eframe::egui;
use std::path::{Path, PathBuf};

pub struct GiockieTestApp {
    pub master_opacity: f32,
    pub status_text: String,
    pub selected_path: Option<PathBuf>,
    pub active_path: Option<PathBuf>,
    pub preview_texture: Option<egui::TextureHandle>,
    pub is_playing: bool,
}

impl Default for GiockieTestApp {
    fn default() -> Self {
        Self {
            master_opacity: 1.0,
            status_text: "Ready (wgpu backend)".to_owned(),
            selected_path: None,
            active_path: None,
            preview_texture: None,
            is_playing: false,
        }
    }
}

impl GiockieTestApp {
    // 切り替え時に呼ぶ「停止」処理
    fn stop_source(&mut self) {
        if self.is_playing {
            self.is_playing = false;
            self.active_path = None;
            // ここに将来「動画スレッドやタイマーを止める処理」を入れる
        }
    }

    // 切り替え時に呼ぶ「開始」処理（画像を読み込んで TextureHandle を更新）
    fn start_source(&mut self, ui: &mut egui::Ui, path: &Path) {
        match image::open(path) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let pixels = rgba.into_flat_samples();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_slice());

                // 既存のテクスチャがあれば上書き、なければ新規作成
                if let Some(tex) = &mut self.preview_texture {
                    tex.set(color_image, egui::TextureOptions::LINEAR);
                } else {
                    self.preview_texture = Some(ui.ctx().load_texture(
                        "preview",
                        color_image,
                        egui::TextureOptions::LINEAR,
                    ));
                }

                self.active_path = Some(path.to_path_buf());
                self.is_playing = true;
                self.status_text = format!("Playing: {}", path.display());
            }
            Err(err) => {
                self.status_text = format!("Load error: {err}");
            }
        }
    }
}

impl eframe::App for GiockieTestApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("giockie-test Prototype");
            ui.label(&self.status_text);
            ui.add(egui::Slider::new(&mut self.master_opacity, 0.0..=1.0).text("Master Opacity"));
            ui.separator();

            // 1. rfd でファイル選択 ＋ 切り替え時の stop() -> start()
            if ui.button("Open File").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.selected_path = Some(path.clone());
                    self.stop_source(); // ① 今動いているものを止める
                    self.start_source(ui, &path); // ② 新しいものを始める
                }
            }

            if let Some(path) = &self.selected_path {
                ui.label(format!("Selected: {}", path.display()));
            }

            ui.separator();

            // 2. プレビュー領域に ui.image で表示
            if let Some(texture) = &self.preview_texture {
                let preview_size = egui::vec2(640.0, 360.0);
                ui.add_sized(preview_size, egui::Image::new(texture).shrink_to_fit());
            } else {
                ui.label("Preview not selected");
            }
        });
    }
}
