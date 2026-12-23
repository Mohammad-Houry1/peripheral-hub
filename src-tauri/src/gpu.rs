//! The light on NVIDIA graphics cards, reached over the card's I2C bus through NVAPI. Only cards in
//! support/graphics-cards.json are touched, and only what shows now changes. Never send what saves to
//! the card: 0xAA or 0x13 to a Gigabyte one, register 0x3F of MSI, 0x0E of ASUS.
use crate::hardware::{Card, CardChip, CARDS};
use std::{
    ffi::c_void,
    mem, ptr,
    time::{Duration, Instant},
};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

/// NV_I2C_INFO, version 3.
#[repr(C)]
struct I2c {
    version: u32,
    display_mask: u32,
    is_ddc_port: u8,
    address: u8,
    register: *mut u8,
    register_len: u32,
    data: *mut u8,
    len: u32,
    speed: u32,
    speed_khz: u32,
    port: u8,
    port_set: u32,
}
type Handle = *mut c_void;
type Transfer = unsafe extern "C" fn(Handle, *mut I2c, *mut u32) -> i32;

/// Something to send: a register, if the chip has them, and the bytes.
type Write = (Option<u8>, Vec<u8>);
/// What shows a steady color at full brightness; the app dims and animates colors itself. `first`
/// when the card may be in another mode.
fn paint(chip: CardChip, zones: u8, first: bool, [r, g, b]: [u8; 3]) -> Vec<Write> {
    let set = |list: &[(u8, u8)]| {
        list.iter()
            .map(|w| (Some(w.0), vec![w.1]))
            .collect::<Vec<_>>()
    };
    let block = |bytes: &[u8]| {
        let mut p = bytes.to_vec();
        p.resize(8, 0);
        (None, p)
    };
    match chip {
        CardChip::Fusion2 => {
            let mode = first.then_some([0x88, 1, 0, 0x63]);
            let bytes = mode.into_iter().chain([[0x40, r, g, b]]).flatten();
            bytes.map(|b| (None, vec![b])).collect()
        }
        CardChip::Fusion2Zones => {
            let mut list = vec![];
            if first {
                list.extend((1..=4).map(|zone| block(&[0x88, 1, 0, 0x63, 0, zone])));
            }
            list.push(block(&[0xB0, 1, r, g, b, r, g, b]));
            list.push(block(&[0xB1, 1, r, g, b]));
            list.push(block(&[0x40, r, g, b, 4]));
            list
        }
        CardChip::Blackwell => (0..zones)
            .map(|zone| {
                let mut p = vec![0x12, 1, 1, 3, 10, r, g, b, 0, zone];
                p.resize(64, 0);
                (None, p)
            })
            .collect(),
        CardChip::Msi => {
            let mut list = set(if first {
                &[(0x36, 100), (0x22, 0x13)]
            } else {
                &[]
            });
            list.extend(set(&[(0x26, 0), (0x30, r), (0x31, g), (0x32, b)]));
            list
        }
        // These only take a color between idle mode and the mode it's for.
        CardChip::Msi2 => set(&[
            (0x2E, 0),
            (0x22, 0x1C),
            (0x30, r),
            (0x31, g),
            (0x32, b),
            (0x36, 100),
            (0x22, 0x13),
        ]),
        CardChip::Aura => {
            let mut list = set(if first { &[(0x07, 1)] } else { &[] });
            list.extend(set(&[(0x04, r), (0x05, g), (0x06, b)]));
            list
        }
    }
}

pub struct Light {
    card: Handle,
    model: &'static Card,
    write: Transfer,
    read: Transfer,
    /// Color last sent, and when.
    shown: Option<([u8; 3], Instant)>,
}

impl Light {
    /// The listed card in this PC, if there is one. Sends nothing to it.
    pub fn detect() -> Option<&'static Card> {
        Self::find()?.first().map(|light| light.model)
    }
    /// Finds a listed card and checks that its lighting chip answers. Changes no color.
    pub fn open() -> Option<Self> {
        Self::find()?
            .into_iter()
            .find(|l| l.answers() == Some(true))
    }
    fn answers(&self) -> Option<bool> {
        let hello = |len: usize, ask: [u8; 2]| {
            let mut p = vec![0; len];
            p[..2].copy_from_slice(&ask);
            self.move_bytes(self.write, None, &mut p)?;
            let mut id = [0; 4];
            self.move_bytes(self.read, None, &mut id)?;
            Some(id)
        };
        let register = |r| {
            let mut value = [0];
            self.move_bytes(self.read, Some(r), &mut value)?;
            Some(value[0])
        };
        Some(match self.model.chip {
            CardChip::Fusion2 => {
                let mut id = [0; 4];
                for b in [0xAB, 0, 0, 0] {
                    self.move_bytes(self.write, None, &mut [b])?;
                }
                for b in id.chunks_mut(1) {
                    self.move_bytes(self.read, None, b)?;
                }
                id[0] == 0xAB && matches!(id[1], 0x10 | 0x11 | 0x12 | 0x14)
            }
            // A bus without the chip can echo the question.
            CardChip::Fusion2Zones => {
                let id = hello(8, [0xAB, 0])?;
                id[0] == 0xAB && id != [0xAB; 4]
            }
            CardChip::Blackwell => matches!(hello(64, [0x10, 1])?, [1, 1 | 2, 1, _]),
            CardChip::Msi | CardChip::Msi2 => register(0x22).is_some(),
            CardChip::Aura => (register(0x20)?, register(0x21)?) == (0x15, 0x89),
        })
    }
    /// A light for each listed card and address that could be this PC's.
    fn find() -> Option<Vec<Self>> {
        unsafe {
            let name: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
            let dll = LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if dll.is_null() {
                return None;
            }
            let query: unsafe extern "C" fn(u32) -> *const c_void = mem::transmute(GetProcAddress(
                dll,
                c"nvapi_QueryInterface".as_ptr().cast(),
            )?);
            let get = |id| Some(query(id)).filter(|p| !p.is_null());
            let init: unsafe extern "C" fn() -> i32 = mem::transmute(get(0x0150_E828)?);
            let list: unsafe extern "C" fn(*mut Handle, *mut u32) -> i32 =
                mem::transmute(get(0xE5AC_921F)?);
            let ids: unsafe extern "C" fn(Handle, *mut u32, *mut u32, *mut u32, *mut u32) -> i32 =
                mem::transmute(get(0x2DDF_B66E)?);
            let write: Transfer = mem::transmute(get(0x283A_C65A)?);
            let read: Transfer = mem::transmute(get(0x4D7B_0709)?);
            let (mut cards, mut count) = ([ptr::null_mut(); 64], 0);
            if init() != 0 || list(cards.as_mut_ptr(), &mut count) != 0 {
                return None;
            }
            let mut found = vec![];
            for card in cards.into_iter().take(count as usize) {
                let (mut device, mut sub, mut rev, mut ext) = (0, 0, 0, 0);
                if ids(card, &mut device, &mut sub, &mut rev, &mut ext) != 0 {
                    continue;
                }
                let same = |c: &&Card| (c.pci.pci(), c.subsystem.pci()) == (device, sub);
                found.extend(CARDS.iter().filter(same).map(|model| Self {
                    card,
                    model,
                    write,
                    read,
                    shown: None,
                }));
            }
            Some(found)
        }
    }
    /// Moves bytes to or from the lighting chip, on port 1, where it sits.
    fn move_bytes(&self, transfer: Transfer, register: Option<u8>, data: &mut [u8]) -> Option<()> {
        let (mut address, mut unknown) = (register.unwrap_or_default(), 0u32);
        let mut info = I2c {
            version: mem::size_of::<I2c>() as u32 | 3 << 16,
            display_mask: 0,
            is_ddc_port: 0,
            address: self.model.address << 1,
            register: &mut address,
            register_len: register.is_some() as u32,
            data: data.as_mut_ptr(),
            len: data.len() as u32,
            speed: 0xFFFF,
            speed_khz: 0,
            port: 1,
            port_set: 1,
        };
        let result = unsafe { transfer(self.card, &mut info, &mut unknown) };
        (result == 0).then_some(())
    }
    /// Shows a color. Changes go out at most 10 times a second to keep the card's bus quiet, and
    /// an unchanged color every 5 seconds in case another app replaced it.
    pub fn show(&mut self, color: [u8; 3]) -> bool {
        // MSI's newer chip goes idle for every color, so an animation would only flicker there.
        // ponytail: its writes also hold up the other lights for 140 ms, a thread would fix that
        let slow = self.model.chip == CardChip::Msi2;
        let pause = Duration::from_millis(if slow { 1000 } else { 90 });
        // No recent color means first use, or the PC slept and the chip may have reset.
        let last = self
            .shown
            .map(|(old, at)| (old, at.elapsed()))
            .filter(|(_, age)| *age < Duration::from_secs(20));
        if last.is_some_and(|(old, age)| {
            age < pause || old == color && (slow || age < Duration::from_secs(5))
        }) {
            return true;
        }
        self.shown = Some((color, Instant::now()));
        let list = paint(self.model.chip, self.model.zones, last.is_none(), color);
        list.into_iter().all(|(register, mut bytes)| {
            let sent = self.move_bytes(self.write, register, &mut bytes).is_some();
            if slow {
                std::thread::sleep(Duration::from_millis(20));
            }
            sent
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i2c_layout() {
        assert_eq!(mem::size_of::<I2c>(), 64);
        assert_eq!(mem::offset_of!(I2c, register), 16);
        assert_eq!(mem::offset_of!(I2c, data), 32);
        assert_eq!(mem::offset_of!(I2c, port), 52);
    }
    #[test]
    fn colors_for_each_chip() {
        let bytes = |chip, zones, first| paint(chip, zones, first, [1, 2, 3]);
        // The card this was tested on takes its commands byte by byte.
        let own: Vec<u8> = bytes(CardChip::Fusion2, 0, true)
            .into_iter()
            .flat_map(|w| w.1)
            .collect();
        assert_eq!(own, [0x88, 1, 0, 0x63, 0x40, 1, 2, 3]);
        let zones = bytes(CardChip::Fusion2Zones, 0, false);
        assert_eq!(zones[0], (None, vec![0xB0, 1, 1, 2, 3, 1, 2, 3]));
        assert_eq!(zones[2], (None, vec![0x40, 1, 2, 3, 4, 0, 0, 0]));
        assert_eq!(bytes(CardChip::Fusion2Zones, 0, true).len(), 7);
        let new = bytes(CardChip::Blackwell, 6, false);
        assert_eq!((new.len(), new[5].1.len()), (6, 64));
        assert_eq!(new[5].1[..10], [0x12, 1, 1, 3, 10, 1, 2, 3, 0, 5]);
        let msi = bytes(CardChip::Msi, 0, true);
        assert_eq!(msi[1], (Some(0x22), vec![0x13]));
        assert_eq!(
            msi[3..],
            [
                (Some(0x30), vec![1]),
                (Some(0x31), vec![2]),
                (Some(0x32), vec![3])
            ]
        );
        assert_eq!(bytes(CardChip::Aura, 0, true)[0], (Some(7), vec![1]));
    }
    #[test]
    fn nothing_is_saved_to_the_card() {
        use CardChip::*;
        for chip in [Fusion2Zones, Blackwell, Msi, Msi2, Aura] {
            for (register, bytes) in paint(chip, 6, true, [9; 3]) {
                let command = register.unwrap_or(bytes[0]);
                let saves: &[u8] = match chip {
                    Msi | Msi2 => &[0x3F],
                    Aura => &[0x0E],
                    _ => &[0xAA, 0x13],
                };
                assert!(!saves.contains(&command), "{chip:?}");
            }
        }
    }
    /// Asks the real card's lighting chip who it is; changes no color.
    #[test]
    #[ignore]
    fn card_answers() {
        assert!(Light::open().is_some());
    }
}
