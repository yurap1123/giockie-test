//ここに各受け渡し用の変数やstruct.enumの変数名や型を決めておく
use std::sync::{Arc, atomic::AtomicBool, mpsc::Receiver};
use std::thread::JoinHandle;

pub struct VideoFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub struct VideoPlayer {
    pub(crate) rx: Option<Receiver<VideoFrame>>,
    pub(crate) stop_flag: Option<Arc<AtomicBool>>,
    pub(crate) worker: Option<JoinHandle<()>>,
}

// Enum には #[default] を付けるだけでOK
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Add,
    Multiply,
    Screen,
}

// 初期値が 0 や false 以外のもの（speed = 1.0, opacity = 1.0, visible_tracks = 8 等）は
// 手動で impl Default を書いておくと超ラク！
impl Default for SlotData {
    fn default() -> Self {
        Self {
            file_name: String::new(),
            hap_rel_path: None,
            speed: 1.0, // ← 0.0 ではなく 1.0 にしたい！
            source_bpm: None,
            play_mode: PlayMode::Loop,
        }
    }
}

impl Default for TrackData {
    fn default() -> Self {
        Self {
            mute: false,
            solo: false,
            opacity: 1.0, // ← 初期値は不透明度 100%！
            blend_mode: BlendMode::Normal,
            active_slot: None,
            slots: std::array::from_fn(|_| SlotData::default()),
        }
    }
}

impl Default for DeckData {
    fn default() -> Self {
        Self {
            visible_tracks: 8,
            tracks: std::array::from_fn(|_| TrackData::default()),
        }
    }
}
