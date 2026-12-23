//! The Razer Kraken V3 Pro. Its receiver takes settings over a serial port instead of HID. Facts are
//! from github.com/Dankestrick/OmaKraken, which recorded Razer's own app.
use super::*;
use crate::peripherals::padded;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows_sys::Win32::Devices::{Communication::*, DeviceAndDriverInstallation::*};

/// The one port that is ever opened: the serial port of this receiver.
fn its_port(ports: &[String]) -> Option<&String> {
    let its = |p: &&String| {
        let p = p.to_lowercase();
        let after = p.split_once("usb#vid_1532&pid_052c").map(|(_, rest)| rest);
        after.is_some_and(|rest| rest.starts_with(['&', '#']))
    };
    let mut found = ports.iter().filter(its);
    found.next().filter(|_| found.next().is_none())
}
/// The paths of all serial ports. They name the device, which a port's number doesn't.
fn ports() -> Vec<String> {
    let kind = windows_sys::core::GUID::from_u128(0x86e0d1e0_8089_11d0_9ce4_08003e301f73);
    let here = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    let mut length = 0;
    let mut all = vec![];
    unsafe {
        let none = std::ptr::null();
        if CM_Get_Device_Interface_List_SizeW(&mut length, &kind, none, here) != CR_SUCCESS {
            return vec![];
        }
        all.resize(length as usize, 0);
        if CM_Get_Device_Interface_ListW(&kind, none, all.as_mut_ptr(), length, here) != CR_SUCCESS
        {
            return vec![];
        }
    }
    let names = all.split(|c| *c == 0).filter(|p| !p.is_empty());
    names.map(String::from_utf16_lossy).collect()
}
pub struct Serial(File);
impl Serial {
    fn open(path: &str) -> Option<Self> {
        let mut options = OpenOptions::new();
        let port = options.read(true).write(true).share_mode(0).open(path);
        let port = Self(port.ok()?);
        unsafe {
            let mut state: DCB = std::mem::zeroed();
            state.DCBlength = std::mem::size_of::<DCB>() as u32;
            if GetCommState(port.0.as_raw_handle(), &mut state) == 0 {
                return None;
            }
            // Plain bytes, with both lines on that say the PC is ready (DTR and RTS).
            state._bitfield = 1 | 1 << 4 | 1 << 12;
            (state.ByteSize, state.Parity, state.StopBits) = (8, NOPARITY, ONESTOPBIT);
            if SetCommState(port.0.as_raw_handle(), &state) == 0 {
                return None;
            }
        }
        Some(port)
    }
}
impl Wire for Serial {
    fn send(&self, p: &[u8]) -> bool {
        (&self.0).write(p).is_ok_and(|n| n == p.len())
    }
    fn receive(&self, ms: i32) -> Option<Vec<u8>> {
        // Whatever is there, or the first that comes in this time.
        let timeouts = COMMTIMEOUTS {
            ReadIntervalTimeout: u32::MAX,
            ReadTotalTimeoutMultiplier: u32::MAX,
            ReadTotalTimeoutConstant: ms.max(1) as u32,
            WriteTotalTimeoutMultiplier: 0,
            WriteTotalTimeoutConstant: 500,
        };
        if unsafe { SetCommTimeouts(self.0.as_raw_handle(), &timeouts) } == 0 {
            return None;
        }
        let mut b = [0; 512];
        let n = (&self.0).read(&mut b).ok().filter(|n| *n > 0)?;
        Some(b[..n].into())
    }
}
impl Drop for Serial {
    fn drop(&mut self) {
        // Closing would wait for what a stuck receiver doesn't take.
        unsafe { PurgeComm(self.0.as_raw_handle(), PURGE_TXCLEAR | PURGE_RXCLEAR) };
    }
}
pub struct Kraken<W = Serial>(W);
const VOICE: u8 = 0x25;
const IDLE: u8 = 0x26;
impl<W: Wire> Kraken<W> {
    fn send(&self, kind: u8, command: u8, data: &[u8]) -> bool {
        let head = [1, 0xf3, 0xff, 0x18, 2, kind, command];
        let mut p = padded(&[&head[..], data].concat(), 28);
        p[27] = p[7..].iter().fold(0, |a: u8, b| a.wrapping_sub(*b));
        self.0.send(&p)
    }
    /// The value of a register.
    fn ask(&self, command: u8) -> Option<Vec<u8>> {
        // What it said earlier isn't the answer.
        for _ in 0..16 {
            if self.0.receive(0).is_none() {
                break;
            }
        }
        if !self.send(0x20, command, &[]) {
            return None;
        }
        let end = Instant::now() + Duration::from_millis(600);
        let mut said = vec![];
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            said.extend(self.0.receive(left)?);
            // Each message starts with 4 and has its length in the third byte.
            while let Some(start) = said.iter().position(|b| *b == 4) {
                said.drain(..start);
                let length = said.get(2).map_or(usize::MAX, |n| *n as usize + 3);
                if said.len() < length {
                    break;
                }
                let message: Vec<u8> = said.drain(..length).collect();
                let is = |i: usize, b: u8| message.get(i) == Some(&b);
                if message.len() > 13 && is(1, 0x0e) && is(8, 0x20) && is(9, command) {
                    return is(6, 0).then(|| message[10..].into());
                }
            }
        }
    }
    pub fn battery(&self) -> Option<Level> {
        let r = self.ask(0x24)?;
        (r[3] <= 100).then_some((r[3], r[0] & 4 > 0))
    }
    /// What a setting is now.
    pub fn value(&self, s: Setting) -> Option<i16> {
        Some(match s {
            Setting::Sidetone => match self.ask(VOICE)?[..2] {
                [0, _] => 0,
                [_, level @ 0..=4] => level as i16 + 1,
                _ => return None,
            },
            Setting::Off => match self.ask(IDLE)?[..3] {
                [0, ..] => 0,
                [_, low, high] => (u16::from_le_bytes([low, high]) / 60) as i16,
                _ => return None,
            },
            _ => return None,
        })
    }
    /// False if the headset didn't take it.
    pub fn set(&self, s: Setting, value: i16) -> bool {
        self.change(s, value).unwrap_or(false)
    }
    fn change(&self, s: Setting, value: i16) -> Option<bool> {
        let command = match s {
            Setting::Sidetone => VOICE,
            Setting::Off => IDLE,
            _ => return None,
        };
        let now = self.ask(command)?;
        let mut data = vec![(value > 0) as u8];
        // Turned off, it keeps its level or time.
        match s {
            _ if value == 0 => data.extend(&now[1..if s == Setting::Off { 3 } else { 2 }]),
            Setting::Off => data.extend((value as u16 * 60).to_le_bytes()),
            _ => data.push(value as u8 - 1),
        }
        let sent = self.send(0x21, command, &data);
        Some(sent && self.ask(command)?.starts_with(&data))
    }
}
/// The headset of the list, if it's this one and its port is there.
pub fn kraken(d: &Device) -> Option<Kraken> {
    if d.audio != Some(Audio::KrakenV3Pro) {
        return None;
    }
    Some(Kraken(Serial::open(its_port(&ports())?)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Answers like the receiver: a few bytes at a time.
    #[derive(Default)]
    struct Fake {
        out: RefCell<Vec<u8>>,
        written: RefCell<Vec<Vec<u8>>>,
        off: bool,
        stubborn: bool,
        odd: bool,
        voice: RefCell<[u8; 2]>,
        idle: RefCell<[u8; 3]>,
    }
    impl Wire for &Fake {
        fn send(&self, p: &[u8]) -> bool {
            assert_eq!(p.len(), 28);
            assert_eq!(p[..5], [1, 0xf3, 0xff, 0x18, 2]);
            assert_eq!(p[7..].iter().fold(0, |a: u8, b| a.wrapping_add(*b)), 0);
            if self.off {
                return true;
            }
            let data = match (p[5], p[6]) {
                (0x20, 0x24) => vec![4, 0, 9, if self.odd { 255 } else { 61 }],
                (0x20, 0x25) => self.voice.borrow().to_vec(),
                (0x20, 0x26) => self.idle.borrow().to_vec(),
                (0x21, _) => {
                    self.written.borrow_mut().push(p[6..11].into());
                    if !self.stubborn && p[6] == 0x25 {
                        self.voice.borrow_mut().copy_from_slice(&p[7..9]);
                    } else if !self.stubborn {
                        self.idle.borrow_mut().copy_from_slice(&p[7..10]);
                    }
                    vec![]
                }
                _ => panic!("unknown question"),
            };
            let mut answer = vec![4, 0x0e, 0x1c, 1, 0xf3, 0xff, 0, 2, p[5], p[6]];
            answer.extend(data);
            answer.resize(31, 0);
            // Something it says on its own comes first.
            self.out.borrow_mut().extend([4, 0xff, 2, 9, 9]);
            self.out.borrow_mut().extend(answer);
            true
        }
        fn receive(&self, _: i32) -> Option<Vec<u8>> {
            let mut out = self.out.borrow_mut();
            let n = out.len().min(7);
            (n > 0).then(|| out.drain(..n).collect())
        }
    }
    #[test]
    fn only_its_own_port_is_opened() {
        let port = |id: &str| format!(r"\\?\USB#{id}#7&1&0&0004#{{86e0d1e0-8089}}");
        let own = port("VID_1532&PID_052C&MI_04");
        let others = [
            r"\\?\ACPI#PNP0501#1#{86e0d1e0-8089}".to_string(),
            port("VID_2341&PID_0043"),
            port("VID_1532&PID_0527&MI_04"),
            port("VID_1532&PID_052CC"),
        ];
        assert_eq!(its_port(&others), None);
        let mut all = others.to_vec();
        all.push(own.clone());
        assert_eq!(its_port(&all), Some(&own));
        // Two of them: which one takes settings isn't known.
        all.push(port("VID_1532&PID_052C&MI_06"));
        assert_eq!(its_port(&all), None);
    }
    #[test]
    fn it_says_and_takes_its_settings() {
        let fake = Fake {
            voice: [1, 3].into(),
            idle: [1, 0x08, 7].into(),
            ..Default::default()
        };
        let k = Kraken(&fake);
        assert_eq!(k.battery(), Some((61, true)));
        assert_eq!(k.value(Setting::Sidetone), Some(4));
        assert_eq!(k.value(Setting::Off), Some(30));
        assert_eq!(k.value(Setting::Eq), None);
        assert!(k.set(Setting::Sidetone, 5) && k.set(Setting::Off, 45));
        // Off keeps the level and the time.
        assert!(k.set(Setting::Sidetone, 0) && k.set(Setting::Off, 0));
        assert_eq!(k.value(Setting::Sidetone), Some(0));
        assert_eq!(k.value(Setting::Off), Some(0));
        assert!(!k.set(Setting::Eq, 1));
        assert_eq!(
            fake.written.take(),
            [
                [0x25, 1, 4, 0, 0],
                [0x26, 1, 0x8c, 0x0a, 0],
                [0x25, 0, 4, 0, 0],
                [0x26, 0, 0x8c, 0x0a, 0],
            ]
        );
    }
    #[test]
    fn nothing_is_written_blindly() {
        // One that is off doesn't answer the first question.
        let off = Fake {
            off: true,
            ..Default::default()
        };
        assert!(!Kraken(&off).set(Setting::Sidetone, 2));
        assert_eq!(Kraken(&off).battery(), None);
        assert!(off.written.take().is_empty());
        // A level that can't be isn't shown.
        let odd = Fake {
            odd: true,
            ..Default::default()
        };
        assert_eq!(Kraken(&odd).battery(), None);
        // One that says yes but does nothing is found out.
        let stubborn = Fake {
            stubborn: true,
            ..Default::default()
        };
        assert!(!Kraken(&stubborn).set(Setting::Sidetone, 2));
    }
}
