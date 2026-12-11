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
