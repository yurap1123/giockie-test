use crate::player::VideoPlayer;
use eframe::egui;
use std::path::PathBuf; //ビデオプレイヤー

// デッキ1枚分のデータ
#[derive(Default)]
pub struct Deck {
    pub path: Option<PathBuf>,                  // 動画ファイルのパス
    pub file_name: String,                      // 画面表示用のファイル名
    pub thumbnail: Option<egui::TextureHandle>, //サムネイル画像
}

pub struct GiockieTestApp {
    pub decks: [Deck; 4],           // Deck 1〜4
    pub active_deck: Option<usize>, // 再生中のデッキ番号（0始まり、None なら停止中）
    pub status_text: String,
    pub preview_texture: Option<egui::TextureHandle>,
    pub is_playing: bool,
    pub player: VideoPlayer,
}

impl Default for GiockieTestApp {
    fn default() -> Self {
        Self {
            decks: Default::default(),
            active_deck: None,
            status_text: "Ready (wgpu backend)".to_owned(),
            preview_texture: None,
            is_playing: false,
            player: VideoPlayer::new(),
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
        fonts
            .families
            .entry(family)
            .or_default()
            .push("jp".to_owned());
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

        //サムネイル
        if let Some(tex) = &self.decks[i].thumbnail {
            ui.add_sized(
                egui::vec2(160.0, 90.0),
                egui::Image::new(tex).shrink_to_fit(),
            );
        } else {
            // サムネがないときの空き枠（高さを揃えると見た目が綺麗）
            ui.allocate_space(egui::vec2(160.0, 90.0));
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
        if ui.button("動画を選ぶ").clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Video", &["mp4", "mov", "avi", "mkv"])
                .pick_file()
        {
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();

            // ① パスとファイル名を保存
            self.decks[i].path = Some(path.clone());
            self.decks[i].file_name = file_name;

            // ② player.rs の extract_thumbnail を呼んでサムネ作成！
            if let Some(frame) = crate::player::extract_thumbnail(&path) {
                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    [frame.width, frame.height],
                    &frame.rgba,
                );
                // デッキごとに名前を変えてテクスチャ登録 ("thumb_0", "thumb_1"...)
                let tex_name = format!("thumb_{i}");
                self.decks[i].thumbnail = Some(ui.ctx().load_texture(
                    tex_name,
                    color_image,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }

        // [切り替え] / [再生中]
        let has_video = self.decks[i].path.is_some();
        let label = if is_active {
            "再生中"
        } else {
            "切り替え"
        };

        if ui
            .add_enabled(!is_active && has_video, egui::Button::new(label))
            .clicked()
            && let Some(path) = self.decks[i].path.clone()
        {
            self.player.play(&path); // ← ★裏スレッドで再生開始（前の動画は自動でstopされる）
            self.active_deck = Some(i);
            self.is_playing = true;
            self.status_text = format!("Playing Deck {}: {}", i + 1, self.decks[i].file_name);
        }
    }
}

impl eframe::App for GiockieTestApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        //メインの出力
        // ★ 1. player.rs から届いた最新フレームをテクスチャに反映
        if let Some(frame) = self.player.try_recv_latest_frame() {
            let color_image =
                egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
            if let Some(tex) = &mut self.preview_texture {
                tex.set(color_image, egui::TextureOptions::LINEAR);
            } else {
                self.preview_texture = Some(ui.ctx().load_texture(
                    "preview",
                    color_image,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        // ★ 再生中は毎フレーム再描画する（これを書かないとマウスを離すと止まる）
        if self.is_playing {
            ui.ctx().request_repaint();
        }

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
            ui.horizontal(|ui| {
                ui.heading("giockie-test Prototype");
                ui.separator();
                ui.label(&self.status_text);
            });
            ui.separator();

            // 残りのスペースいっぱいに 16:9 の大きいプレビュー枠を作る
            ui.centered_and_justified(|ui| {
                let avail = ui.available_size();
                let max_w = avail.x.max(160.0);
                let max_h = avail.y.max(90.0);
                let preview_w = max_w.min(max_h * 16.0 / 9.0);
                let preview_h = preview_w * 9.0 / 16.0;
                let preview_size = egui::vec2(preview_w, preview_h);

                // 枠の領域を確保して黒く塗る
                let (rect, _) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
                ui.painter().rect_filled(rect, 4.0, egui::Color32::BLACK);

                if let Some(texture) = &self.preview_texture {
                    ui.put(rect, egui::Image::new(texture).shrink_to_fit());
                } else {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "下のデッキから動画を選んで「切り替え」を押してください",
                        egui::FontId::proportional(18.0),
                        egui::Color32::GRAY,
                    );
                }
            });
        });
    }
}
