//! Keyboards on ROYUAN boards, sold under many names. A USB ID is shared by dozens of them, so each
//! is asked which board it is. They take one live color for the whole keyboard; a color for each key
//! would be written to their memory every time, so the app never sends those.
use super::*;
use std::collections::BTreeMap;

/// 64-byte feature reports, in both directions.
pub trait Wire {
    fn set(&self, p: &[u8]) -> bool;
    fn get(&self) -> Option<Vec<u8>>;
}
impl Wire for HidDevice {
    fn set(&self, p: &[u8]) -> bool {
        self.send_feature_report(p).is_ok()
    }
    fn get(&self) -> Option<Vec<u8>> {
        let mut b = vec![0; 65];
        self.get_feature_report(&mut b).ok()?;
        Some(b[1..].to_vec())
    }
}
pub fn ask(w: &impl Wire, question: u8) -> Option<Vec<u8>> {
    if !w.set(&royuan(&[question])) {
        return None;
    }
    // Until it's ready, it repeats an older answer.
    (0..20).find_map(|_| {
        thread::sleep(Duration::from_millis(20));
        w.get().filter(|r| r[0] == question)
    })
}
fn board(w: &impl Wire) -> Option<u32> {
    let r = ask(w, 0x8F)?;
    Some(u32::from_le_bytes(r[1..5].try_into().ok()?))
}
/// The mode in which it shows what it's sent.
const LIVE: u8 = 21;
/// What a keyboard plays by itself: mode, speed, brightness, flags and color.
type Own = [u8; 7];
fn light(own: Own) -> Vec<u8> {
    royuan(&[&[7], &own[..]].concat())
}
/// Switches the keyboard to live color. Whether it did, and what it played before, which is `saved`
/// if it was in that mode already. The keyboard may write its mode to its memory, so it's only sent
/// when lighting starts and ends.
fn claim(w: &impl Wire, saved: Option<Own>) -> Option<(bool, Own)> {
    let own: Own = ask(w, 0x87)?[1..8].try_into().ok()?;
    if own[0] == LIVE {
        return Some((true, saved.unwrap_or([1, 4, 4, 7, 0xFA, 0xFA, 0xFA])));
    }
    if !w.set(&light([LIVE, 4, 4, 0, 0xFA, 0xFF, 0xFA])) {
        return None;
    }
    let live = ask(w, 0x87).is_some_and(|r| r[1] == LIVE);
    if !live {
        w.set(&light(own));
    }
    Some((live, own))
}
/// Takes over a keyboard's lights. Whether it shows live colors, and what gives it its own lighting
/// back. That is saved too, as Windows can shut down before the app sends it.
pub fn take(dev: &HidDevice, unit: &str) -> Option<(bool, Packet)> {
    let file = root().join("keyboard-lights.json");
    let mut all: BTreeMap<String, Own> = fs::read(&file)
        .ok()
        .and_then(|s| serde_json::from_slice(&s).ok())
        .unwrap_or_default();
    let (live, own) = claim(dev, all.get(unit).copied())?;
    if live && all.insert(unit.into(), own) != Some(own) {
        let _ = serde_json::to_vec(&all).map(|s| write_atomic(&file, &s));
    }
    Some((live, Packet::Feature(light(own))))
}
/// The parts that could be a listed board's, each with its unit.
fn parts(api: &HidApi) -> Vec<(String, &DeviceInfo)> {
    let listed = |d: &DeviceInfo| {
        let mut boards = KEYBOARDS.iter().filter(|k| !k.boards.is_empty());
        boards.any(|k| k.usb.iter().any(|id| id.is(d)))
    };
    let takes = |d: &&DeviceInfo| {
        d.usage_page() == 0xFFFF
            && listed(d)
            && caps(d).is_some_and(|c| c.FeatureReportByteLength == 65)
    };
    let list = api.device_list().filter(takes);
    list.map(|d| (unit(&d.path().to_string_lossy()), d))
        .collect()
}
/// The unit and board number of every such keyboard that is plugged in. Each is asked once.
pub fn boards(api: &HidApi) -> Vec<(String, u32)> {
    static KNOWN: Mutex<Vec<(String, u32)>> = Mutex::new(vec![]);
    let parts = parts(api);
    // Held while asking, so that two threads don't get each other's answers.
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    known.retain(|(unit, _)| parts.iter().any(|p| p.0 == *unit));
    for (unit, d) in parts {
        if known.iter().all(|k| k.0 != unit) {
            if let Some(number) = d.open_device(api).ok().and_then(|dev| board(&dev)) {
                known.push((unit, number));
            }
        }
    }
    known.clone()
}
/// Opens the keyboards of this model, except those in `have`.
pub fn open(api: &HidApi, d: &Device, have: &[String]) -> Vec<(String, HidDevice)> {
    let parts = parts(api);
    let mine = |(unit, number): &(String, u32)| d.boards.contains(number) && !have.contains(unit);
    let units = boards(api).into_iter().filter(mine);
    units
        .filter_map(|(unit, _)| {
            let mut parts = parts.iter().filter(|p| p.0 == unit);
            let dev = parts.find_map(|p| p.1.open_device(api).ok())?;
            Some((unit, dev))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Keyboard {
        /// Mode, speed, brightness, flags and color.
        light: RefCell<[u8; 7]>,
        asked: RefCell<u8>,
        /// Answers that come late, as others were still on their way.
        late: RefCell<u8>,
        modes: u8,
        writes: RefCell<u8>,
    }
    fn keyboard(light: [u8; 7], modes: u8) -> Keyboard {
        Keyboard {
            light: light.into(),
            asked: 0.into(),
            late: 0.into(),
            modes,
            writes: 0.into(),
        }
    }
    impl Wire for Keyboard {
        fn set(&self, p: &[u8]) -> bool {
            assert_eq!((p.len(), p[0]), (65, 0));
            let p = &p[1..];
            let at = if p[0] == 7 { 8 } else { 7 };
            let sum = p[..at].iter().map(|b| *b as u32).sum::<u32>() as u8;
            assert_eq!(p[at], 0xFF - sum);
            match p[0] {
                7 => {
                    *self.writes.borrow_mut() += 1;
                    if p[1] <= self.modes {
                        self.light.borrow_mut().copy_from_slice(&p[1..8]);
                    }
                }
                op => {
                    *self.asked.borrow_mut() = op;
                    *self.late.borrow_mut() = 2;
                }
            }
            true
        }
        fn get(&self) -> Option<Vec<u8>> {
            let mut late = self.late.borrow_mut();
            let mut r = vec![0; 64];
            if *late > 0 {
                *late -= 1;
                r[0] = 0x0E;
                return Some(r);
            }
            r[0] = *self.asked.borrow();
            match r[0] {
                0x87 => r[1..8].copy_from_slice(&*self.light.borrow()),
                0x8F => r[1..5].copy_from_slice(&2902u32.to_le_bytes()),
                op => panic!("{op:02X}"),
            }
            Some(r)
        }
    }
    #[test]
    fn its_own_lighting_comes_back() {
        let own = [4, 2, 3, 7, 10, 20, 30];
        let k = keyboard(own, 25);
        assert_eq!(board(&k), Some(2902));
        let (live, before) = claim(&k, None).unwrap();
        assert!(live && k.light.borrow()[0] == 21);
        k.set(&light(before));
        assert_eq!(*k.light.borrow(), own);
        // Left in live mode when Windows shut down: not written again, and what it had is known.
        let k = keyboard([21, 4, 4, 0, 1, 2, 3], 25);
        assert_eq!(claim(&k, Some(own)), Some((true, own)));
        assert_eq!(claim(&k, None).unwrap().1[0], 1);
        assert_eq!(*k.writes.borrow(), 0);
        // Set by its keys since: that counts, not what was saved.
        let k = keyboard(own, 25);
        assert_eq!(claim(&k, Some([2; 7])), Some((true, own)));
    }
    #[test]
    fn a_board_without_live_color_is_left_as_it_was() {
        let own = [4, 2, 3, 7, 10, 20, 30];
        let k = keyboard(own, 19);
        assert!(!claim(&k, None).unwrap().0);
        assert_eq!(*k.light.borrow(), own);
    }
}
