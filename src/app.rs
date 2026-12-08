use eframe::egui;
use std::path::{Path, PathBuf};

// デッキ1枚分のデータ
#[derive(Default)]
pub struct Deck {
    pub path: Option<PathBuf>, // 動画ファイルのパス
    pub file_name: String,     // 画面表示用のファイル名
}

pub struct GiockieTestApp {
    pub decks: [Deck; 4],          // Deck 1〜4
    pub active_deck: Option<usize>, // 再生中のデッキ番号（0始まり、None なら停止中）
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
            decks: Default::default(),
            active_deck: None,
            master_opacity: 1.0,
            status_text: "Ready (wgpu backend)".to_owned(),
            selected_path: None,
            active_path: None,
            preview_texture: None,
            is_playing: false,
        }
    }
}

// 日本語を表示できるように Windows の日本語フォントを読み込む（起動時に1回だけ呼ぶ）
pub fn setup_japanese_font(ctx: &egui::Context) {
    let Ok(bytes) = std::fs::read("C:/Windows/Fonts/meiryo.ttc") else {
        return; // 見つからなければ標準フォントのまま
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("jp".to_owned(), egui::FontData::from_owned(bytes).into());
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("jp".to_owned());
    }
    ctx.set_fonts(fonts);
}

impl GiockieTestApp {
    // デッキカード1枚分の UI
    fn deck_card(&mut self, ui: &mut egui::Ui, i: usize) {
        let is_active = self.active_deck == Some(i);

        // デッキ名（再生中なら ▶ と [ON] を付けて色を変える）
        if is_active {
            ui.colored_label(
                egui::Color32::LIGHT_GREEN,
                egui::RichText::new(format!("▶Deck {} [ON]", i + 1)).strong(),
            );
        } else {
            ui.label(egui::RichText::new(format!("Deck {}", i + 1)).strong());
        }

        // ファイル名
        let deck = &self.decks[i];
        if deck.file_name.is_empty() {
            ui.weak("(未設定)");
        } else {
            ui.label(&deck.file_name);
        }

        ui.add_space(4.0);

        // [動画を選ぶ]（中身は2行目担当: rfd でファイル選択して decks[i] に入れる）
        if ui.button("動画を選ぶ").clicked() {
            // TODO: rfd でファイル選択
        }

        // [切り替え] / [再生中]
        let label = if is_active { "再生中" } else { "切り替え" };
        if ui.add_enabled(!is_active, egui::Button::new(label)).clicked() {
            // TODO(2行目担当): 停止 → 開始 を呼ぶ
            // 見た目確認用に active_deck だけ切り替えておく
            self.active_deck = Some(i);
        }
    }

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
        // 下半分: 4つのデッキカード（CentralPanel より先に出す必要がある）
        egui::Panel::bottom("decks")
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.columns(4, |cols| {
                    for (i, col) in cols.iter_mut().enumerate() {
                        col.group(|ui| {
                            ui.set_min_width(ui.available_width());
                            self.deck_card(ui, i);
                        });
                    }
                });
                ui.add_space(8.0);
            });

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
