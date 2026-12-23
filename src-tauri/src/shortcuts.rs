//! Key combinations that work in any program, through Windows' RegisterHotKey.
use crate::model::{Shortcut, SHORTCUTS};
use std::{
    collections::BTreeMap,
    sync::mpsc::{channel, Sender},
    thread,
};
use windows_sys::Win32::{
    System::Threading::GetCurrentThreadId,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

type List = BTreeMap<String, Shortcut>;
pub struct Shortcuts {
    /// Windows ties hotkeys to the thread that registers them, so one thread does it all.
    thread: u32,
    tx: Sender<List>,
}
impl Shortcuts {
    /// `run` gets one of SHORTCUTS when its keys are pressed; `taken` the name of a combination
    /// another program already uses.
    pub fn start(
        run: impl Fn(&'static str) + Send + 'static,
        taken: impl Fn(String) + Send + 'static,
    ) -> Self {
        let (tx, rx) = channel::<List>();
        let (id_tx, id) = channel();
        thread::spawn(move || unsafe {
            let mut msg: MSG = std::mem::zeroed();
            // Gives the thread its message queue, so nothing posted from here on is lost.
            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            let _ = id_tx.send(GetCurrentThreadId());
            let mut active = List::new();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY {
                    if let Some(action) = SHORTCUTS.get(msg.wParam) {
                        run(action);
                    }
                }
                while let Ok(list) = rx.try_recv() {
                    if list == active {
                        continue;
                    }
                    for i in 0..SHORTCUTS.len() {
                        UnregisterHotKey(std::ptr::null_mut(), i as i32);
                    }
                    for (i, action) in SHORTCUTS.iter().enumerate() {
                        let Some(s) = list.get(*action) else {
                            continue;
                        };
                        let mods = s.mods as u32 | MOD_NOREPEAT;
                        if RegisterHotKey(std::ptr::null_mut(), i as i32, mods, s.key as u32) == 0 {
                            taken(s.label.clone());
                        }
                    }
                    active = list;
                }
            }
        });
        Self {
            thread: id.recv().unwrap_or_default(),
            tx,
        }
    }
    pub fn set(&self, list: &List) {
        let _ = self.tx.send(list.clone());
        unsafe { PostThreadMessageW(self.thread, WM_APP, 0, 0) };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    /// Registers Ctrl + Alt + Shift + F24, which no keyboard has, and lets it go at the end.
    #[test]
    fn runs_its_action_and_reports_taken_keys() {
        let wait = Duration::from_secs(2);
        let list = |action: &str| {
            let combo = Shortcut {
                mods: 7,
                key: VK_F24 as u8,
                label: "F24 combo".into(),
            };
            List::from([(action.to_string(), combo)])
        };
        let start = || {
            let (ran, runs) = channel();
            let (told, taken) = channel();
            let run = move |action| ran.send(action).unwrap();
            let s = Shortcuts::start(run, move |label| told.send(label).unwrap());
            (s, runs, taken)
        };
        let (a, runs, taken) = start();
        a.set(&list("next"));
        assert!(taken.recv_timeout(Duration::from_millis(200)).is_err());
        let next = SHORTCUTS.iter().position(|x| *x == "next").unwrap();
        unsafe { PostThreadMessageW(a.thread, WM_HOTKEY, next, 0) };
        assert_eq!(runs.recv_timeout(wait), Ok("next"));
        let (b, _runs, taken) = start();
        b.set(&list("lights"));
        assert_eq!(taken.recv_timeout(wait), Ok("F24 combo".to_string()));
        // Removing it frees the keys for the other one.
        a.set(&List::new());
        thread::sleep(Duration::from_millis(200));
        b.set(&List::new());
        b.set(&list("lights"));
        assert!(taken.recv_timeout(Duration::from_millis(200)).is_err());
        b.set(&List::new());
        thread::sleep(Duration::from_millis(100));
    }
}
