//! What wakes the panel.
//!
//! A drum may be struck from the host while nothing on the panel moves. The
//! audio thread must not wake a window, and a window that wants to look for
//! itself has to be painted to do so: asked for a frame later, the editor
//! paints every one until then. So a thread of its own looks, sixty times a
//! second, and asks for a frame when there is something to see. At rest
//! nothing is painted but a sign of life every two seconds: when it stays
//! away the window is closed, and the thread ends.

use crate::params::DreamerParams;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread::{Builder, JoinHandle, park_timeout};
use std::time::Duration;

const LOOK: Duration = Duration::from_millis(16);
/// Looks without a frame until the thread knocks, and until it gives up.
const KNOCK: u32 = 125;
const GONE: u32 = 190;

#[derive(Default)]
struct Shared {
    /// Frames painted so far.
    frames: AtomicU32,
    over: AtomicBool,
}

pub struct Watch {
    window: egui::Context,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Watch {
    pub fn new(window: &egui::Context, params: &Arc<DreamerParams>) -> Self {
        let shared = Arc::new(Shared::default());
        let (ctx, params, s) = (window.clone(), params.clone(), shared.clone());
        let look = move || {
            let struck = || params.stage.hits.iter().fold(0u32, |a, h| a.wrapping_add(h.load(Ordering::Relaxed)));
            let (mut seen, mut frames, mut alone) = (struck(), 0, 0);
            while alone < GONE && !s.over.load(Ordering::Relaxed) {
                park_timeout(LOOK);
                let painted = s.frames.load(Ordering::Relaxed);
                alone = if painted == frames { alone + 1 } else { 0 };
                frames = painted;
                let now = struck();
                if now != seen || alone == KNOCK {
                    seen = now;
                    ctx.request_repaint();
                }
            }
        };
        let thread = Builder::new().name("dreamer-watch".into()).stack_size(64 << 10).spawn(look).ok();
        Self { window: window.clone(), shared, thread }
    }

    /// A frame is being painted in `window`. False if nobody watches over it.
    pub fn frame(&self, window: &egui::Context) -> bool {
        self.shared.frames.fetch_add(1, Ordering::Relaxed);
        self.window == *window && self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for Watch {
    /// The thread must be gone before the plug-in is.
    fn drop(&mut self) {
        self.shared.over.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Whether `window` asks for a frame within `ms`.
    fn asks(window: &egui::Context, ms: u64) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) {
            if window.has_requested_repaint() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    /// Paint until the window has no more wishes.
    fn paint(window: &egui::Context, watch: &Watch) {
        for _ in 0..4 {
            let _ = window.run_ui(egui::RawInput::default(), |_| assert!(watch.frame(window)));
        }
    }

    #[test]
    fn a_hit_asks_for_a_frame_and_silence_for_one_in_two_seconds() {
        let (window, params) = (egui::Context::default(), Arc::new(DreamerParams::new()));
        let watch = Watch::new(&window, &params);
        paint(&window, &watch);
        assert!(!asks(&window, 200), "nothing happened");
        params.stage.note(3, 20);
        assert!(asks(&window, 1000), "a drum was struck");
        paint(&window, &watch);
        assert!(!asks(&window, 1000) && asks(&window, 4000), "is somebody there?");
        // Nobody answers: it ends by itself, and says so.
        let t = Instant::now();
        while !watch.thread.as_ref().unwrap().is_finished() {
            assert!(t.elapsed() < Duration::from_secs(10));
            std::thread::sleep(LOOK);
        }
        assert!(!watch.frame(&window));
    }

    #[test]
    fn it_ends_at_once_with_the_panel() {
        let (window, params) = (egui::Context::default(), Arc::new(DreamerParams::new()));
        let watch = Watch::new(&window, &params);
        assert!(watch.frame(&window) && !watch.frame(&egui::Context::default()), "another window needs another watch");
        let t = Instant::now();
        drop(watch);
        assert!(t.elapsed() < Duration::from_millis(500));
        assert_eq!(Arc::strong_count(&params), 1);
    }
}
