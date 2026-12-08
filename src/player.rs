use ffmpeg_sidecar::command::FfmpegCommand;
use ffmpeg_sidecar::event::FfmpegEvent;
//ffmpegのインクルード
use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
};
use std::thread::{self, JoinHandle};

// UI側（app.rs）に渡す1フレーム分のデータ
pub struct VideoFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub struct VideoPlayer {
    rx: Option<Receiver<VideoFrame>>,
    stop_flag: Option<Arc<AtomicBool>>,
    worker: Option<JoinHandle<()>>,
}

impl VideoPlayer {
    pub fn new() -> Self {
        // ※アプリ起動時に1回だけ ffmpeg.exe を準備する
        let _ = ffmpeg_sidecar::download::auto_download();
        Self {
            rx: None,
            stop_flag: None,
            worker: None,
        }
    }

    pub fn stop(&mut self) {
        if let Some(flag) = self.stop_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        // スレッドが終わるのを待つ（channelが閉じられるのでffmpeg側も止まる）
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        self.rx = None;
    }

    pub fn play(&mut self, path: &Path) {
        self.stop(); // ① まず今の動画を確実に止める

        let (tx, rx) = mpsc::sync_channel::<VideoFrame>(2);
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let path_buf = path.to_path_buf();

        let handle = thread::spawn(move || {
            let Some(path_str) = path_buf.to_str() else {
                return;
            };

            // -re: 元の動画のFPSで再生 / -stream_loop -1: 無限ループ
            let Ok(mut child) = FfmpegCommand::new()
                .args(["-re", "-stream_loop", "-1"])
                .input(path_str)
                .args([
                    "-vf",
                    "scale='min(1280,iw)':-2", // 4K等の重い動画は最大幅1280pxに抑える安全装置
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                ])
                .output("-")
                .spawn()
            else {
                return;
            };

            if let Ok(iter) = child.iter() {
                for event in iter {
                    // 切り替えや停止が押されたらすぐ抜ける
                    if stop_clone.load(Ordering::Relaxed) {
                        break;
                    }
                    if let FfmpegEvent::OutputFrame(frame) = event {
                        let vf = VideoFrame {
                            width: frame.width as usize,
                            height: frame.height as usize,
                            rgba: frame.data,
                        };
                        // キューが詰まっていれば古いフレームは捨てる（遅延防止）
                        let _ = tx.try_send(vf);
                    }
                }
            }

            // 【超重要】裏の ffmpeg.exe を確実に終了させる
            let _ = child.kill();
            let _ = child.wait();
        });

        self.rx = Some(rx);
        self.stop_flag = Some(stop_flag);
        self.worker = Some(handle);
    }

    // 溜まっているフレームを読み飛ばして「最新の1枚」だけを返す
    pub fn try_recv_latest_frame(&self) -> Option<VideoFrame> {
        let rx = self.rx.as_ref()?;
        let mut latest = None;
        while let Ok(frame) = rx.try_recv() {
            latest = Some(frame);
        }
        latest
    }
}

// アプリ終了時に必ず裏のffmpegを止める安全装置
impl Drop for VideoPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

//最初の1フレームを切り出して返す関数
pub fn extract_thumbnail(path: &Path) -> Option<VideoFrame> {
    let path_str = path.to_str()?;

    let mut child = FfmpegCommand::new()
        .input(path_str)
        // 1枚だけ(-vframes 1)、幅320pxに縮小(高さ自動)、RGBA形式で出力
        .args([
            "-vframes",
            "1",
            "-vf",
            "scale=320:-2",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
        ])
        .output("-")
        .spawn()
        .ok()?;

    let mut result = None;
    if let Ok(iter) = child.iter() {
        for event in iter {
            if let FfmpegEvent::OutputFrame(frame) = event {
                result = Some(VideoFrame {
                    width: frame.width as usize,
                    height: frame.height as usize,
                    rgba: frame.data,
                });
                break; // 1枚取れたらすぐループを抜ける
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    result
}
