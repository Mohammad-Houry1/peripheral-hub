//! The lights on memory sticks. They hang on the motherboard's own small bus, which only a driver can
//! reach: PawnIO, which the user installs, and which takes administrator rights. So this runs in a
//! helper that follows the app's settings and ends with it. Only sticks of makers in `MAKERS` are
//! asked, and their timings (addresses 0x50 to 0x57) are never written. Colors are saved only on old
//! sticks that can't do without.
use crate::{
    devices::{hid::*, led_colors, zone_play},
    gpu::{ene, ene_lamps, text, Effect, Look, Steady, Write},
    hardware::registry,
    helper::{app_process, Helper},
    model::Config,
};
use serde::Serialize;
use std::{
    ffi::{c_char, CStr},
    mem,
    path::{Path, PathBuf},
    ptr,
    thread::sleep,
    time::{Duration, Instant},
};
use windows_sys::{
    core::HRESULT,
    Win32::{
        Foundation::{HANDLE, HMODULE, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::{
            LibraryLoader::*,
            SystemInformation::{GetSystemFirmwareTable, RSMB},
            Threading::*,
        },
    },
};

/// The name of the memory's look among the device looks.
const LOOK: &str = "RAM";

struct Stick {
    maker: String,
    part: String,
    /// 4 or 5, or 0 for something else.
    ddr: u8,
}
/// Brands with lights that the app knows, how the maker can be written, and how its part numbers
/// start: many boards don't know the maker.
const MAKERS: [(&str, &[&str], &[&str]); 7] = [
    (
        "Corsair",
        &["corsair"],
        &["CMW", "CMH", "CMT", "CMG", "CMN", "CMP"],
    ),
    ("Kingston", &[], &["KF4", "KF5"]),
    ("HyperX", &[], &["KHX", "HX4"]),
    (
        "G.Skill",
        &["g.skill", "g skill", "g-skill"],
        &["F4-", "F5-"],
    ),
    ("XPG", &["adata", "a-data", "xpg"], &["AX4U", "AX5U"]),
    ("TEAMGROUP", &["team group", "teamgroup"], &["TEAMGROUP"]),
    ("GeIL", &["geil", "golden empire"], &[]),
];
impl Stick {
    fn name(&self) -> String {
        format!("{} {}", self.brand().unwrap_or(&self.maker), self.part)
    }
    fn brand(&self) -> Option<&'static str> {
        let maker = self.maker.to_lowercase();
        let known = |(_, names, parts): &&(_, &[&str], &[&str])| {
            names.iter().any(|n| maker.contains(n))
                || parts.iter().any(|p| self.part.starts_with(p))
        };
        MAKERS.iter().find(known).map(|m| m.0)
    }
}
/// The memory in the BIOS's own list of what's in the PC (SMBIOS), as Windows hands it out.
fn sticks(raw: &[u8]) -> Vec<Stick> {
    let mut list = vec![];
    let mut rest = raw.get(8..).unwrap_or_default();
    while let [kind, len @ 4..=255, ..] = *rest {
        let Some((body, after)) = rest.split_at_checked(len.into()) else {
            break;
        };
        // Then its texts, each with a zero at the end, and one more zero.
        let Some(end) = after.windows(2).position(|w| w == [0, 0]) else {
            break;
        };
        let texts: Vec<_> = after[..end].split(|&b| b == 0).collect();
        let text = |number: u8| {
            let text = texts.get((number as usize).wrapping_sub(1));
            String::from_utf8_lossy(text.copied().unwrap_or_default())
                .trim()
                .to_string()
        };
        if kind == 17 && body.len() > 0x1A && body[0x0C..0x0E] != [0, 0] {
            list.push(Stick {
                maker: text(body[0x17]),
                part: text(body[0x1A]),
                ddr: match body[0x12] {
                    26 => 4,
                    34 | 35 => 5,
                    _ => 0,
                },
            });
        }
        rest = &after[end + 2..];
    }
    list
}
fn installed() -> Vec<Stick> {
    let mut raw = vec![];
    // First how long it is, then the list itself.
    for _ in 0..2 {
        let len = raw.len() as u32;
        let len = unsafe { GetSystemFirmwareTable(RSMB, 0, raw.as_mut_ptr(), len) };
        raw.resize(len as usize, 0);
    }
    sticks(&raw)
}
/// The memory, for a hardware report.
pub fn report() -> String {
    let line = |s: &Stick| {
        let known = s.brand().map_or("not supported", |_| "may have lights");
        let kind = match s.ddr {
            0 => "other kind".into(),
            n => format!("DDR{n}"),
        };
        format!("{}, {kind}: {known}\n", s.name())
    };
    installed().iter().map(line).collect()
}

/// Reads and writes of one register, as on every SMBus. None if nothing answers.
trait Bus {
    fn read(&self, at: u8, register: u8, word: bool) -> Option<u16>;
    fn write(&self, at: u8, write: &Write) -> Option<()>;
}
/// An address and what to write there.
type Step = (u8, Write);
fn put(at: u8, register: u8, value: u8) -> Step {
    (at, (Some(register), vec![value]))
}

/// What lights the sticks. Kingston's are lit together, because each change needs a pause.
enum Chip {
    Corsair {
        at: u8,
        leds: usize,
        /// The first LED is at the other end.
        reverse: bool,
    },
    Fury {
        at: Vec<u8>,
        leds: usize,
        /// The effect each stick had.
        before: Vec<u8>,
    },
    Ene {
        at: u8,
        lamps: Vec<u16>,
    },
    // These keep every change, so they play looks by themselves; see `play`.
    CorsairOld {
        at: u8,
        leds: usize,
    },
    /// The first Vengeance RGB, with one light.
    Vengeance {
        at: u8,
    },
    /// One chip for all sticks.
    HyperX,
}
impl Chip {
    fn leds(&self) -> usize {
        match self {
            Chip::Corsair { leds, .. } | Chip::Fury { leds, .. } => *leds,
            Chip::Ene { lamps, .. } => lamps.len(),
            Chip::CorsairOld { .. } | Chip::Vengeance { .. } | Chip::HyperX => 1,
        }
    }
    /// What shows these colors, if it shows the old ones now or something unknown.
    fn paint(&self, old: Option<&[[u8; 3]]>, colors: &[[u8; 3]]) -> Vec<Step> {
        let new = |led: usize| old.is_none_or(|old| old[led] != colors[led]);
        match self {
            Chip::Corsair { at, leds, reverse } => {
                let mut packet = vec![*leds as u8];
                if *reverse {
                    packet.extend(colors.iter().rev().flatten());
                } else {
                    packet.extend(colors.iter().flatten());
                }
                packet.push(crc8(&packet));
                packet.resize(packet.len().max(32), 0);
                let part = |(register, bytes): (u8, &[u8])| {
                    let bytes = [&[bytes.len() as u8], bytes].concat();
                    (*at, (Some(register), bytes))
                };
                (0x31..).zip(packet.chunks(32)).map(part).collect()
            }
            Chip::Fury { at, .. } => {
                let mut list = vec![(8, 0x53)];
                if old.is_none() {
                    // On its own rather than as part of a row of sticks, then colors from the app.
                    list.extend([(0x0B, 0), (8, 0x44), (8, 0x53), (9, 0x10)]);
                    list.extend([(0x20, 100), (0x27, at.len().min(4) as u8)]);
                }
                for (led, color) in colors.iter().enumerate() {
                    for (part, value) in color.iter().enumerate() {
                        if old.is_none_or(|old| old[led][part] != *value) {
                            list.push(((0x50 + 3 * led + part) as u8, *value));
                        }
                    }
                }
                list.push((8, 0x44));
                list.iter()
                    .flat_map(|&(register, value)| {
                        at.iter().map(move |&at| put(at, register, value))
                    })
                    .collect()
            }
            Chip::Ene { at, lamps } => {
                let mut list = vec![];
                if old.is_none() {
                    // Colors from the app, then apply.
                    list.extend(ene(0x8020, &[1]));
                    list.extend(ene(0x80A0, &[1]));
                }
                for led in (0..lamps.len()).filter(|&led| new(led)) {
                    let [r, g, b] = colors[led];
                    list.extend(ene(lamps[led], &[r, b, g]));
                }
                list.into_iter().map(|write| (*at, write)).collect()
            }
            Chip::CorsairOld { .. } | Chip::Vengeance { .. } | Chip::HyperX => vec![],
        }
    }
    /// For those that keep every change: what makes them play a look by themselves. It wears their
    /// memory, so send it only when the look changes.
    fn play(&self, look: &Look) -> Option<Vec<Step>> {
        let [r, g, b] = look.color;
        Some(match *self {
            Chip::CorsairOld { at, leds } => {
                let keep = |data: &[u8], what| {
                    let data = data.iter().map(|&b| put(at, 0x20, b));
                    let start = [put(at, 0x0B, 0), put(at, 0x21, 0)].into_iter();
                    let all = start.chain(data).chain([put(at, 0x82, what)]);
                    all.collect::<Vec<Step>>()
                };
                let (mode, bright) = match look.effect {
                    Effect::Solid => (0x10, 255),
                    Effect::Breathing => (1, 255),
                    Effect::Cycle => (8, (look.brightness.min(100) as u16 * 255 / 100) as u8),
                };
                let mut set = vec![mode, look.speed.min(100) / 34, 1, 0];
                set.extend([r, g, b, bright, 0, 0, 0, bright]);
                set.resize(20, 0);
                if look.effect == Effect::Cycle {
                    set[2] = 0;
                }
                let mut list = keep(&set, 1);
                if look.effect == Effect::Solid {
                    list.extend(keep(&[r, g, b, 255].repeat(leds), 2));
                }
                list
            }
            Chip::Vengeance { at } => {
                // One color at a time, so white stands in for the rainbow.
                let white = (look.brightness.min(100) as u16 * 255 / 100) as u8;
                let [r, g, b] = match look.effect {
                    Effect::Cycle => [white; 3],
                    _ => look.color,
                };
                [(0xA4, 0), (0xB0, r), (0xB1, g), (0xB2, b), (0xA6, 0)]
                    .map(|(register, value)| put(at, register, value))
                    .into()
            }
            Chip::HyperX => {
                let speed = look.speed.min(100) as u16;
                let time = |register, ms: u16| {
                    let [high, low] = ms.to_be_bytes();
                    [(register, high), (register + 1, low)]
                };
                let mut mode = vec![];
                let mut color = vec![(0xEC, r), (0xED, g), (0xEE, b), (0xDD, 100)];
                match look.effect {
                    Effect::Solid => mode.push((0xE4, 9)),
                    Effect::Breathing => {
                        let fade = 2000 - speed * 19;
                        mode.push((0xE4, 3));
                        mode.extend([time(0xD7, fade), time(0xD9, fade), time(0xDB, 0)].concat());
                    }
                    Effect::Cycle => {
                        let each = 1500 - speed * 25 / 2;
                        mode.push((0xE3, 4));
                        mode.extend([time(0xD3, each), time(0xD5, each)].concat());
                        color = vec![(0xDD, look.brightness.min(100))];
                    }
                }
                [mode, color]
                    .into_iter()
                    .flat_map(|part| [vec![(0xE1, 1)], part, vec![(0xE1, 2), (0xE1, 3)]].concat())
                    .map(|(register, value)| put(HYPERX_AT, register, value))
                    .collect()
            }
            _ => return None,
        })
    }
    /// What makes the sticks play their own effect again. Corsair's do that after a restart, and
    /// those that keep a look keep it.
    fn release(&self) -> Vec<Step> {
        match self {
            Chip::Corsair { .. }
            | Chip::CorsairOld { .. }
            | Chip::Vengeance { .. }
            | Chip::HyperX => vec![],
            Chip::Fury { at, before, .. } => {
                let all = |register, value| at.iter().map(move |&at| put(at, register, value));
                let old = at.iter().zip(before).map(|(&at, &mode)| put(at, 9, mode));
                all(8, 0x53).chain(old).chain(all(8, 0x44)).collect()
            }
            Chip::Ene { at, .. } => [ene(0x8020, &[0]), ene(0x80A0, &[1])]
                .into_iter()
                .flatten()
                .map(|write| (*at, write))
                .collect(),
        }
    }
    fn send(&self, bus: &impl Bus, steps: &[Step]) -> Option<()> {
        let mut block = vec![];
        for (i, (at, write)) in steps.iter().enumerate() {
            let old = matches!(self, Chip::CorsairOld { .. });
            match write.0 {
                Some(0x21) if old => block.clear(),
                Some(0x20) if old => block.extend(&write.1),
                // Only what arrived right may be kept.
                Some(0x82) if old && bus.read(*at, 0x42, false)? != u16::from(crc8(&block)) => {
                    return None;
                }
                _ => {}
            }
            bus.write(*at, write)?;
            if old && write.0 == Some(0x82) {
                // Until it's done keeping it.
                for _ in 0..5 {
                    sleep(Duration::from_millis(10));
                    if bus.read(*at, 0x30, false).is_some_and(|s| s & 8 == 0) {
                        break;
                    }
                }
            }
            let last = steps.get(i + 1).is_none_or(|next| next.1 .0 != write.0);
            if last && matches!(self, Chip::Fury { .. }) {
                sleep(FURY_PAUSE);
            }
        }
        Some(())
    }
}
/// CRC-8, polynomial 7.
fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |crc, byte| {
        (0..8).fold(crc ^ byte, |c: u8, _| (c << 1) ^ ((c >> 7) * 7))
    })
}

/// Corsair's sticks. Older firmware doesn't take live colors, only looks that it keeps.
fn corsair(bus: &impl Bus) -> Vec<Chip> {
    let open = |at: u8| {
        let known = matches!(bus.read(at, 0x43, false)?, 0x1A..=0x1C)
            && matches!(bus.read(at, 0x44, false)?, 1 | 3 | 4);
        if !known {
            return None;
        }
        // Its description, from the start.
        bus.write(at, &(Some(0x61), vec![0]))?;
        bus.write(at, &(Some(0x21), vec![0]))?;
        let info: Option<Vec<u8>> = (0..32)
            .map(|_| bus.read(at, 0x40, false).map(|b| b as u8))
            .collect();
        let info = info?;
        if bus.read(at, 0x42, false)? != u16::from(crc8(&info)) {
            return None;
        }
        let (leds, reverse) = match u16::from_le_bytes([info[2], info[3]]) {
            // Vengeance RGB PRO, PRO SL, DDR5 and SHUGO.
            0x100 | 0x101 | 0x300 | 0x301 | 0x700 | 0x701 | 0x900 | 0x901 | 0x910 | 0x911
            | 0xA00 | 0xA01 | 0xA10 | 0xA11 => (10, false),
            // Vengeance RGB RS.
            0x400 | 0x401 | 0xB00 | 0xB01 => (6, false),
            // Dominator Platinum and Titanium.
            0x200 | 0x201 | 0x600 | 0x601 | 0x800 | 0x801 | 0x810 | 0x811 => (12, true),
            _ => return None,
        };
        Some(match info[28] {
            4.. => Chip::Corsair { at, leds, reverse },
            _ => Chip::CorsairOld { at, leds },
        })
    };
    (0x58..=0x5F).chain(0x18..=0x1F).filter_map(open).collect()
}

/// Corsair's first sticks with lights.
fn vengeance(bus: &impl Bus) -> Vec<Chip> {
    let known = |at: &u8| (0xA0..0xB0).all(|i| bus.read(*at, i, false) == Some(0xBA));
    let at = (0x58..=0x5F).chain(0x18..=0x1F).filter(known);
    at.map(|at| Chip::Vengeance { at }).collect()
}

/// Where HyperX sticks have their one chip. It can't say what it is, so it's only used when the BIOS
/// lists such a stick.
const HYPERX_AT: u8 = 0x27;
const FURY_PAUSE: Duration = Duration::from_millis(10);
/// Kingston FURY sticks: Beast and Renegade.
fn fury(bus: &impl Bus, ddr5: bool) -> Option<Chip> {
    let (base, leds) = if ddr5 { (0x60, 12) } else { (0x58, 10) };
    let (mut at, mut before) = (vec![], vec![]);
    for slot in 0..8 {
        // Reading the chip with a stick's timings shows whether there is one.
        if bus.read(0x50 + slot, 0, false).is_none() {
            continue;
        }
        let light = base + slot;
        let mark = |value| {
            let done = bus.write(light, &(Some(8), vec![value]));
            sleep(FURY_PAUSE);
            done
        };
        if mark(0x53).is_none() {
            continue;
        }
        let get = |register| bus.read(light, register, true).map(|w| (w >> 8) as u8);
        let signed = (1..)
            .zip(b"FURY")
            .all(|(i, letter)| get(i) == Some(*letter));
        let model = get(6);
        let known = signed
            && if ddr5 {
                matches!(model, Some(0x10 | 0x11 | 0x12 | 0x15))
            } else {
                matches!(model, Some(0x21 | 0x23))
            };
        if let Some(mode) = get(9).filter(|_| known) {
            at.push(light);
            before.push(mode);
        }
        mark(0x44);
    }
    (!at.is_empty()).then_some(Chip::Fury { at, leds, before })
}

/// Where sticks with ENE's chip can be.
const ENE_AT: [u8; 16] = [
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x4F, 0x66, 0x67, 0x39, 0x3A, 0x3B, 0x3C, 0x3D,
];
/// The chip on G.Skill's sticks and those of many others.
fn ene_sticks(bus: &impl Bus) -> Vec<Chip> {
    let is_ene = |at: u8| (0..16).all(|i| bus.read(at, 0xA0 + i, false) == Some(i.into()));
    // After power on they all share an address. One slot after the other gets a free one.
    let mut free = ENE_AT
        .into_iter()
        .filter(|&at| at != 0x77 && bus.read(at, 0, false).is_none());
    for slot in 0..8 {
        if !is_ene(0x77) {
            break;
        }
        let Some(new) = free.next() else { break };
        for write in [ene(0x80F8, &[slot]), ene(0x80F9, &[new << 1])].concat() {
            bus.write(0x77, &write);
        }
    }
    let open = |at: u8| {
        let read = |start: u16, len: u16| -> Option<Vec<u8>> {
            let get = |register: u16| {
                bus.write(at, &(Some(0), register.to_be_bytes().into()))?;
                bus.read(at, 0x81, false).map(|b| b as u8)
            };
            (start..start + len).map(get).collect()
        };
        if !is_ene(at) {
            return None;
        }
        let name = text(&read(0x1000, 16)?);
        // ASUS motherboards have the same chip at this address.
        if at == 0x4F && !name.starts_with("DIMM_LED") && !name.starts_with("AUDA0") {
            return None;
        }
        let lamps = ene_lamps(&name, &read(0x1C00, 4)?);
        (!lamps.is_empty()).then_some(Chip::Ene { at, lamps })
    };
    ENE_AT.into_iter().filter_map(open).collect()
}
fn find(bus: &impl Bus, sticks: &[Stick]) -> Vec<Chip> {
    let has = |brand| sticks.iter().find(|s| s.brand() == Some(brand));
    let mut list = vec![];
    if let Some(stick) = has("Corsair") {
        list.extend(corsair(bus));
        if stick.ddr == 4 {
            list.extend(vengeance(bus));
        }
    }
    let hyperx = has("HyperX").is_some_and(|stick| stick.ddr == 4);
    if hyperx && bus.read(HYPERX_AT, 0, false).is_some() {
        list.push(Chip::HyperX);
    }
    if let Some(stick) = has("Kingston") {
        list.extend(fury(bus, stick.ddr == 5));
    }
    if ["G.Skill", "XPG", "TEAMGROUP", "GeIL"]
        .into_iter()
        .any(|brand| has(brand).is_some())
    {
        list.extend(ene_sticks(bus));
    }
    list
}
/// The colors from one end of a stick to the other, t seconds in.
fn colors(c: &Config, t: f64, leds: usize) -> Vec<[u8; 3]> {
    let look = c.device_looks.get(LOOK).cloned().unwrap_or_default();
    let last = (leds.max(2) - 1) as f64;
    let at: Vec<_> = (0..leds).map(|led| led as f64 / last).collect();
    led_colors(c, &look, t, &at)
}

type Open = unsafe extern "system" fn(*mut HANDLE) -> HRESULT;
type Load = unsafe extern "system" fn(HANDLE, *const u8, usize) -> HRESULT;
type Execute = unsafe extern "system" fn(
    HANDLE,
    *const c_char,
    *const u64,
    usize,
    *mut u64,
    usize,
    *mut usize,
) -> HRESULT;
type Close = unsafe extern "system" fn(HANDLE) -> HRESULT;
/// The motherboard's SMBus through PawnIO.
struct Smbus {
    execute: Execute,
    pawn: HANDLE,
    /// Every program that uses the bus takes this first.
    lock: HANDLE,
    /// How many ports the memory can be on.
    ports: u64,
}
/// Where PawnIO's installer put its library, if it's there. Only administrators can write to either.
fn library() -> Option<PathBuf> {
    let key = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PawnIO";
    let folder = registry(key, "InstallLocation").filter(|f| !f.is_empty());
    let folder = folder.unwrap_or("C:\\Program Files\\PawnIO".into());
    let dll = Path::new(folder.trim_matches('"')).join("PawnIOLib.dll");
    (dll.is_absolute() && dll.exists()).then_some(dll)
}
impl Smbus {
    fn new() -> Option<Self> {
        let path = library()?;
        let path: Vec<u16> = path.to_str()?.encode_utf16().chain([0]).collect();
        unsafe {
            let flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
            let dll: HMODULE = LoadLibraryExW(path.as_ptr(), ptr::null_mut(), flags);
            if dll.is_null() {
                return None;
            }
            let get = |name: &CStr| GetProcAddress(dll, name.as_ptr().cast());
            let open: Open = mem::transmute(get(c"pawnio_open")?);
            let load: Load = mem::transmute(get(c"pawnio_load")?);
            let execute: Execute = mem::transmute(get(c"pawnio_execute")?);
            let close: Close = mem::transmute(get(c"pawnio_close")?);
            let name = c"Global\\Access_SMBUS.HTP.Method";
            let lock = CreateMutexA(ptr::null(), 0, name.as_ptr().cast());
            if lock.is_null() {
                return None;
            }
            // One for Intel's chipsets and one for AMD's. Each refuses the other's.
            let modules: [(&[u8], u64); 2] = [
                (include_bytes!("../pawnio/SmbusI801.bin"), 1),
                (include_bytes!("../pawnio/SmbusPIIX4.bin"), 2),
            ];
            for (module, ports) in modules {
                let mut pawn = ptr::null_mut();
                if open(&mut pawn) != 0 {
                    return None;
                }
                if load(pawn, module.as_ptr(), module.len()) == 0 {
                    let bus = Self {
                        execute,
                        pawn,
                        lock,
                        ports,
                    };
                    // Sleep while the bus works. Not every version can.
                    bus.run(c"ioctl_set_sleep_mode", &[2], &mut []);
                    return Some(bus);
                }
                close(pawn);
            }
            None
        }
    }
    fn run(&self, what: &CStr, input: &[u64], output: &mut [u64]) -> Option<()> {
        unsafe {
            let locked = WaitForSingleObject(self.lock, 1000);
            if locked != WAIT_OBJECT_0 && locked != WAIT_ABANDONED {
                return None;
            }
            let mut len = 0;
            let result = (self.execute)(
                self.pawn,
                what.as_ptr(),
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                output.len(),
                &mut len,
            );
            ReleaseMutex(self.lock);
            (result == 0).then_some(())
        }
    }
    /// Uses the lights on the first port that has some.
    fn lights(&self, sticks: &[Stick]) -> Vec<Chip> {
        for port in 0..self.ports {
            if self.ports > 1 {
                self.run(c"ioctl_piix4_port_sel", &[port], &mut [0]);
            }
            let found = find(self, sticks);
            if !found.is_empty() {
                return found;
            }
        }
        vec![]
    }
}
/// What the driver takes for one transfer: address, 1 to read, register, kind and data.
fn transfer(at: u8, read: bool, register: u8, kind: u64, data: &[u8]) -> [u64; 9] {
    let mut bytes = [0; 40];
    bytes[..data.len()].copy_from_slice(data);
    let mut all = [at.into(), read.into(), register.into(), kind, 0, 0, 0, 0, 0];
    for (to, from) in all[4..].iter_mut().zip(bytes.as_chunks().0) {
        *to = u64::from_le_bytes(*from);
    }
    all
}
const TRANSFER: &CStr = c"ioctl_smbus_xfer";
impl Bus for Smbus {
    fn read(&self, at: u8, register: u8, word: bool) -> Option<u16> {
        let kind = if word { 3 } else { 2 };
        let mut out = [0; 5];
        self.run(TRANSFER, &transfer(at, true, register, kind, &[]), &mut out)?;
        Some(out[0] as u16 & if word { 0xFFFF } else { 0xFF })
    }
    fn write(&self, at: u8, (register, data): &Write) -> Option<()> {
        let kind = match data.len() {
            1 => 2,
            2 => 3,
            // Starts with its length.
            _ => 5,
        };
        let input = transfer(at, false, (*register)?, kind, data);
        self.run(TRANSFER, &input, &mut [0; 5])
    }
}

/// The program that would fight over this memory's lights, if one is running.
fn busy(brands: &[&'static str]) -> Option<&'static str> {
    let processes = process_names();
    let app = brands.iter().find_map(|b| maker_app(b, &processes));
    rgb_app(&processes).or(app)
}
fn brands(sticks: &[Stick]) -> Vec<&'static str> {
    let mut list: Vec<_> = sticks.iter().filter_map(Stick::brand).collect();
    list.dedup();
    list
}
/// The helper: lights the memory until the app with this process ID ends or turns it off.
pub fn helper(app: u32, settings: &Path) -> i32 {
    let Some(app) = app_process(app) else {
        return 1;
    };
    let sticks = installed();
    let brands = brands(&sticks);
    let Some(bus) = Smbus::new() else { return 2 };
    // Another program may be using the bus, so ask only when it's closed.
    if busy(&brands).is_some() {
        return 4;
    }
    let chips = bus.lights(&sticks);
    if chips.is_empty() {
        return 3;
    }
    let mut shown: Vec<Option<(Vec<[u8; 3]>, Instant)>> = vec![None; chips.len()];
    let mut steady: Vec<Steady> = chips.iter().map(|_| Steady::default()).collect();
    let release = |shown: &mut [Option<_>]| {
        for (chip, shown) in chips.iter().zip(shown) {
            if shown.take().is_some() {
                chip.send(&bus, &chip.release());
            }
        }
    };
    let start = Instant::now();
    let (mut config, mut checked, mut paused) = (None, None::<Instant>, false);
    loop {
        if checked.is_none_or(|at| at.elapsed() > Duration::from_secs(1)) {
            // Only reads: the helper must not write where any program can put a link.
            let new = std::fs::read(settings).ok();
            let new = new.and_then(|s| serde_json::from_slice::<Config>(&s).ok());
            config = new.or(config);
            if let Some(c) = &mut config {
                c.validate();
            }
            paused = busy(&brands).is_some();
            checked = Some(Instant::now());
        }
        let Some(c) = config.as_ref().filter(|c| c.ram_rgb) else {
            release(&mut shown);
            return 0;
        };
        let now = Instant::now();
        if paused {
            shown.fill(None);
            steady.fill_with(Steady::default);
        } else {
            let look = c.device_looks.get(LOOK).cloned().unwrap_or_default();
            let look = zone_play(c, &look);
            for ((chip, shown), steady) in chips.iter().zip(&mut shown).zip(&mut steady) {
                if let Some(steps) = chip.play(&look) {
                    if steady.due(look, now) && chip.send(&bus, &steps).is_none() {
                        *steady = Steady::default();
                    }
                    continue;
                }
                let new = colors(c, start.elapsed().as_secs_f64(), chip.leds());
                // Now and then all of it again, as the sticks forget it when the PC sleeps.
                let old = shown.take_if(|(_, all)| all.elapsed() < Duration::from_secs(20));
                let since = old.as_ref().map_or(now, |old| old.1);
                let old = old.map(|old| old.0);
                let done = old.as_ref() == Some(&new)
                    || chip.send(&bus, &chip.paint(old.as_deref(), &new)).is_some();
                *shown = done.then_some((new, since));
            }
        }
        // Leaves the bus to other programs most of the time.
        let wait = (2 * now.elapsed()).max(Duration::from_millis(100));
        if unsafe { WaitForSingleObject(app, wait.as_millis() as u32) } != WAIT_TIMEOUT {
            release(&mut shown);
            return 0;
        }
    }
}

static HELPER: Helper = Helper::new();
/// How the memory's lights are doing.
#[derive(Serialize)]
pub struct Memory {
    name: String,
    /// PawnIO is installed.
    driver: bool,
    /// The app lights them now.
    running: bool,
    /// The program that keeps the app from it.
    app: Option<&'static str>,
}
/// None if no stick is of a maker whose lights the app knows. Changes nothing.
pub fn state() -> Option<Memory> {
    let sticks = installed();
    let name = sticks.iter().find(|s| s.brand().is_some())?.name();
    Some(Memory {
        name,
        driver: library().is_some(),
        running: HELPER.running(),
        app: busy(&brands(&sticks)),
    })
}
/// Starts the helper. Windows asks the user first.
pub fn start(settings: &Path) -> Result<(), String> {
    let refused = |code| match code {
        2 => "PawnIO doesn't work on this PC. Restart Windows if you just installed it.".into(),
        3 => "Didn't find lights on your memory that the app can control.".into(),
        4 => "Close other lighting apps first, then try again.".into(),
        _ => format!("Couldn't light the memory ({code})."),
    };
    // Looking for the sticks takes a moment.
    HELPER.start("--ram", settings, 4000, refused)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};
    /// Memory sticks that answer like real ones: plain registers, and the numbered ones behind them.
    #[derive(Default)]
    struct Fake {
        plain: HashMap<(u8, u8), u16>,
        deep: HashMap<(u8, u16), u8>,
        /// A Corsair stick's description, given one byte at a time.
        info: Vec<u8>,
        at: RefCell<(u16, usize)>,
        sent: RefCell<Vec<(u8, Write)>>,
    }
    impl Bus for Fake {
        fn read(&self, at: u8, register: u8, _: bool) -> Option<u16> {
            let mut state = self.at.borrow_mut();
            match register {
                0x81 => Some(*self.deep.get(&(at, state.0)).unwrap_or(&0) as u16),
                0x40 => {
                    state.1 += 1;
                    self.info.get(state.1 - 1).map(|&b| b.into())
                }
                0x42 => Some(crc8(&self.info).into()),
                _ => self.plain.get(&(at, register)).copied(),
            }
        }
        fn write(&self, at: u8, write: &Write) -> Option<()> {
            if let (Some(0), [a, b]) = (write.0, &write.1[..]) {
                self.at.borrow_mut().0 = u16::from_be_bytes([*a, *b]);
            }
            self.sent.borrow_mut().push((at, write.clone()));
            Some(())
        }
    }
    fn byte(at: u8, register: u8, value: u8) -> Step {
        (at, (Some(register), vec![value]))
    }

    #[test]
    fn sticks_are_read_from_the_bios() {
        let stick = |maker: &str, part: &str, kind: u8, size: u16| {
            let mut s = vec![17, 0x28, 1, 0];
            s.resize(0x28, 0);
            s[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
            s[0x12] = kind;
            (s[0x17], s[0x1A]) = (1, 2);
            s.extend(maker.bytes().chain([0]).chain(part.bytes()).chain([0, 0]));
            s
        };
        let mut raw = vec![0; 8];
        // A structure without strings, an empty slot, a stick, and the end.
        raw.extend([4, 4, 0, 0, 0, 0]);
        raw.extend(stick("NO DIMM", "NO DIMM", 2, 0));
        raw.extend(stick("Kingston", "KF556C40-16     ", 34, 16384));
        raw.extend([127, 4, 0, 0, 0, 0]);
        let found = sticks(&raw);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].name().as_str(), found[0].ddr),
            ("Kingston KF556C40-16", 5)
        );
        assert!(sticks(&raw[..40]).is_empty() && sticks(&[]).is_empty());
    }
    #[test]
    fn only_known_makers_are_asked() {
        let brand = |maker: &str, part: &str| {
            let stick = Stick {
                maker: maker.into(),
                part: part.into(),
                ddr: 5,
            };
            stick.brand()
        };
        assert_eq!(brand("Kingston", "KF556C40-16"), Some("Kingston"));
        // Many boards don't know the maker.
        assert_eq!(brand("Unknown", "CMH32GX5M2B6000C30"), Some("Corsair"));
        assert_eq!(brand("04CD", "F5-6000J3038F16G"), Some("G.Skill"));
        assert_eq!(brand("A-DATA Technology", "AX5U6000C3016G"), Some("XPG"));
        assert_eq!(brand("Team Group Inc", "UD5-6000"), Some("TEAMGROUP"));
        // Older ones have another chip.
        assert_eq!(brand("Kingston", "KHX3200C16D4/8GX"), Some("HyperX"));
        assert_eq!(brand("Kingston", "HX432C16PB3A/8"), Some("HyperX"));
        assert_eq!(brand("Crucial Technology", "CT16G48C40U5.M8A1"), None);
        assert_eq!(brand("Micron Technology", "MTC8C1084S1UC48BA1"), None);
    }
    #[test]
    fn corsair_sticks() {
        let mut bus = Fake::default();
        bus.plain.extend([
            ((0x19, 0x43), 0x1A),
            ((0x19, 0x44), 4),
            ((0x18, 0x43), 0x55),
        ]);
        bus.info = vec![0; 32];
        (bus.info[2], bus.info[3], bus.info[28]) = (0, 7, 4);
        let found = corsair(&bus);
        assert!(matches!(
            found[..],
            [Chip::Corsair {
                at: 0x19,
                leds: 10,
                reverse: false
            }]
        ));
        let steps = found[0].paint(None, &[[1, 2, 3]; 10]);
        let mut packet = vec![10];
        packet.extend([1, 2, 3].repeat(10));
        packet.push(crc8(&packet));
        let part = |register, bytes: &[u8]| {
            (
                0x19,
                (Some(register), [&[bytes.len() as u8], bytes].concat()),
            )
        };
        assert_eq!(steps, [part(0x31, &packet)]);
        // The tall ones have their first LED at the other end and need two blocks.
        let tall = Chip::Corsair {
            at: 0x19,
            leds: 12,
            reverse: true,
        };
        let mut colors = [[0; 3]; 12];
        colors[11] = [9, 8, 7];
        let steps = tall.paint(None, &colors);
        assert_eq!(steps[0].1 .1[..5], [32, 12, 9, 8, 7]);
        assert_eq!((steps[1].1 .0, steps[1].1 .1.len()), (Some(0x32), 7));
        // Firmware that only takes looks it saves, and a stick nobody knows.
        bus.info[28] = 3;
        *bus.at.borrow_mut() = (0, 0);
        assert!(matches!(
            corsair(&bus)[..],
            [Chip::CorsairOld { at: 0x19, leds: 10 }]
        ));
        (bus.info[28], bus.info[3]) = (4, 0x77);
        *bus.at.borrow_mut() = (0, 0);
        assert!(corsair(&bus).is_empty());
        // The usual test value of this checksum.
        assert_eq!(crc8(b"123456789"), 0xF4);
    }
    const SOLID: Look = Look {
        effect: Effect::Solid,
        color: [1, 2, 3],
        brightness: 0,
        speed: 0,
    };
    fn plays(chip: &Chip, look: Look) -> Vec<(u8, u8)> {
        let steps = chip.play(&look).unwrap();
        steps.iter().map(|s| (s.1 .0.unwrap(), s.1 .1[0])).collect()
    }
    #[test]
    fn older_corsair_sticks_keep_their_look() {
        let chip = Chip::CorsairOld { at: 0x19, leds: 10 };
        let block = |data: &[u8], id| {
            let data = data.iter().map(|&b| (0x20, b));
            let all = [(0x0B, 0), (0x21, 0)].into_iter().chain(data);
            all.chain([(0x82, id)]).collect::<Vec<_>>()
        };
        let set = |start: [u8; 12]| [&start[..], &[0; 8]].concat();
        let steady = set([0x10, 0, 1, 0, 1, 2, 3, 255, 0, 0, 0, 255]);
        let colors = [1, 2, 3, 255].repeat(10);
        assert_eq!(
            plays(&chip, SOLID),
            [block(&steady, 1), block(&colors, 2)].concat()
        );
        let breathing = Look {
            effect: Effect::Breathing,
            speed: 100,
            ..SOLID
        };
        let pulse = set([1, 2, 1, 0, 1, 2, 3, 255, 0, 0, 0, 255]);
        assert_eq!(plays(&chip, breathing), block(&pulse, 1));
        let cycle = Look {
            effect: Effect::Cycle,
            color: [0; 3],
            brightness: 100,
            speed: 50,
        };
        assert_eq!(plays(&chip, cycle)[2..5], [(0x20, 8), (0x20, 1), (0x20, 0)]);

        // It keeps only what arrived right.
        let mut bus = Fake::default();
        bus.plain.insert((0x19, 0x30), 0);
        bus.info = pulse;
        assert!(chip.send(&bus, &chip.play(&breathing).unwrap()).is_some());
        assert_eq!(bus.sent.take().last(), Some(&byte(0x19, 0x82, 1)));
        assert!(chip.send(&bus, &chip.play(&SOLID).unwrap()).is_none());
        assert!(bus.sent.take().iter().all(|s| s.1 .0 != Some(0x82)));
    }
    #[test]
    fn the_first_vengeance_rgb() {
        let mut bus = Fake::default();
        bus.plain
            .extend((0xA0..0xB0).map(|register| ((0x1A, register), 0xBA)));
        bus.plain.insert((0x1B, 0xA0), 0xBA);
        let found = vengeance(&bus);
        assert!(matches!(found[..], [Chip::Vengeance { at: 0x1A }]));
        assert!(bus.sent.take().is_empty());
        let color = [(0xA4, 0), (0xB0, 1), (0xB1, 2), (0xB2, 3), (0xA6, 0)];
        assert_eq!(plays(&found[0], SOLID), color);
    }
    #[test]
    fn hyperx_sticks() {
        let mut bus = Fake::default();
        let stick = |ddr| Stick {
            maker: "Kingston".into(),
            part: "HX432C16PB3A/8".into(),
            ddr,
        };
        assert!(find(&bus, &[stick(4)]).is_empty());
        bus.plain.insert((0x27, 0), 0);
        assert!(find(&bus, &[stick(5)]).is_empty());
        let found = find(&bus, &[stick(4)]);
        assert!(matches!(found[..], [Chip::HyperX]));
        assert!(bus.sent.take().is_empty());
        let steps = found[0].play(&SOLID).unwrap();
        assert!(steps.iter().all(|s| s.0 == 0x27));
        let color = [
            (0xE1, 1),
            (0xEC, 1),
            (0xED, 2),
            (0xEE, 3),
            (0xDD, 100),
            (0xE1, 2),
            (0xE1, 3),
        ];
        let mode = [(0xE1, 1), (0xE4, 9), (0xE1, 2), (0xE1, 3)];
        assert_eq!(plays(&found[0], SOLID), [&mode[..], &color].concat());
        let breathing = Look {
            effect: Effect::Breathing,
            ..SOLID
        };
        let steps = plays(&found[0], breathing);
        let fade = [(0xD7, 7), (0xD8, 0xD0), (0xD9, 7), (0xDA, 0xD0)];
        assert_eq!(steps[1], (0xE4, 3));
        assert_eq!(steps[2..6], fade);
        assert_eq!(steps[6..8], [(0xDB, 0), (0xDC, 0)]);
        let cycle = Look {
            effect: Effect::Cycle,
            color: [0; 3],
            brightness: 60,
            speed: 100,
        };
        let steps = plays(&found[0], cycle);
        let times = [(0xD3, 0), (0xD4, 250), (0xD5, 0), (0xD6, 250)];
        assert_eq!(steps[1], (0xE3, 4));
        assert_eq!(steps[2..6], times);
        assert_eq!(
            steps[6..],
            [
                (0xE1, 2),
                (0xE1, 3),
                (0xE1, 1),
                (0xDD, 60),
                (0xE1, 2),
                (0xE1, 3)
            ]
        );
    }
    #[test]
    fn kingston_sticks() {
        let mut bus = Fake::default();
        // Slots 1 and 3 have a stick, but only the one in slot 3 has lights.
        bus.plain.extend([((0x51, 0), 0x51), ((0x53, 0), 0x51)]);
        for (i, letter) in b"FURY".iter().enumerate() {
            bus.plain
                .insert((0x63, i as u8 + 1), (*letter as u16) << 8 | 1);
        }
        bus.plain.extend([((0x63, 6), 0x1000), ((0x63, 9), 0x0200)]);
        let found = fury(&bus, true);
        let Some(Chip::Fury {
            at,
            leds: 12,
            before,
        }) = &found
        else {
            panic!("not found")
        };
        assert_eq!((&at[..], &before[..]), (&[0x63][..], &[2][..]));
        // Nothing was sent to where no stick is, and what was opened was closed.
        let sent = bus.sent.take();
        assert_eq!(sent.first(), Some(&byte(0x61, 8, 0x53)));
        assert_eq!(sent.last(), Some(&byte(0x63, 8, 0x44)));
        assert!(sent.iter().all(|s| [0x61, 0x63].contains(&s.0)));

        let chip = Chip::Fury {
            at: vec![0x61, 0x63],
            leds: 12,
            before: vec![0, 0],
        };
        let mut colors = [[1, 2, 3]; 12];
        let steps = chip.paint(None, &colors);
        assert_eq!(steps[..2], [byte(0x61, 8, 0x53), byte(0x63, 8, 0x53)]);
        assert!(steps.contains(&byte(0x61, 9, 0x10)) && steps.contains(&byte(0x63, 0x73, 3)));
        assert_eq!(steps[steps.len() - 1], byte(0x63, 8, 0x44));
        // Then only what changed.
        let old = colors;
        colors[1][2] = 9;
        assert_eq!(
            chip.paint(Some(&old), &colors)[2..4],
            [byte(0x61, 0x55, 9), byte(0x63, 0x55, 9)]
        );
        assert_eq!(chip.paint(Some(&old), &colors).len(), 6);
        // Afterwards the sticks play what they did before.
        assert!(chip.release().contains(&byte(0x61, 9, 0)));
    }
    #[test]
    fn sticks_with_the_chip_of_most_others() {
        let mut bus = Fake::default();
        let mut stick = |at: u8, name: &[u8]| {
            bus.plain.extend((0..16).map(|i| ((at, 0xA0 + i as u8), i)));
            bus.deep
                .extend((0..).zip(name).map(|(i, &b)| ((at, 0x1000 + i), b)));
            bus.deep.insert((at, 0x1C02), 8);
        };
        stick(0x70, b"AUDA0-E6K5-0101");
        stick(0x71, b"DIMM_LED-0103");
        // The lights of a motherboard answer the same way here.
        stick(0x4F, b"AUMA0-E6K5-0106");
        let found = ene_sticks(&bus);
        let [Chip::Ene { at: 0x70, lamps }, Chip::Ene {
            at: 0x71,
            lamps: old,
        }] = &found[..]
        else {
            panic!("{}", found.len())
        };
        assert_eq!(
            (lamps.len(), lamps[1], old.len(), old[1]),
            (8, 0x8103, 5, 0x8003)
        );
        let steps = found[0].paint(None, &[[1, 2, 3]; 8]);
        assert_eq!(steps[0], (0x70, (Some(0), vec![0x80, 0x20])));
        assert_eq!(steps[5], (0x70, (Some(3), vec![3, 1, 3, 2])));
        // Then only the LEDs that changed.
        let mut colors = [[1, 2, 3]; 8];
        colors[7] = [0; 3];
        let steps = found[0].paint(Some(&[[1, 2, 3]; 8]), &colors);
        assert_eq!(steps[0], (0x70, (Some(0), vec![0x81, 0x15])));
        assert_eq!(steps.len(), 2);
        // Its own effect again. 0xAA would save.
        let end = found[0].release();
        assert_eq!((end[1].1 .1[0], end[3].1 .1[0]), (0, 1));

        // Fresh from power on, they all share one address and have to move first.
        let mut bus = Fake::default();
        bus.plain
            .extend((0..16).map(|i| ((0x77, 0xA0 + i as u8), i)));
        bus.plain.insert((0x70, 0), 0);
        ene_sticks(&bus);
        let sent = bus.sent.take();
        assert_eq!(
            sent[..4],
            [
                (0x77, (Some(0), vec![0x80, 0xF8])),
                byte(0x77, 1, 0),
                (0x77, (Some(0), vec![0x80, 0xF9])),
                byte(0x77, 1, 0x71 << 1),
            ]
        );
    }
    #[test]
    fn the_spd_is_never_written() {
        let mut bus = Fake::default();
        for at in 0..128 {
            bus.plain.insert((at, 0), 0);
        }
        corsair(&bus);
        fury(&bus, true);
        fury(&bus, false);
        ene_sticks(&bus);
        vengeance(&bus);
        assert!(!bus.sent.borrow().is_empty());
        assert!(bus
            .sent
            .borrow()
            .iter()
            .all(|s| !(0x50..0x58).contains(&s.0)));
    }
    #[test]
    fn colors_run_along_the_stick() {
        let mut c = Config {
            ram_rgb: true,
            rgb_enabled: true,
            brightness: 100,
            ..Default::default()
        };
        c.color = "FF0000".into();
        assert_eq!(colors(&c, 0.0, 3), [[255, 0, 0]; 3]);
        c.kb_effect = "wave".into();
        let wave = colors(&c, 0.0, 10);
        assert_ne!(wave[0], wave[9]);
        c.lights_off = true;
        assert_eq!(colors(&c, 0.0, 2), [[0; 3]; 2]);
    }
    /// Prints what answers on this PC's memory bus. Changes no color. Needs PawnIO and an
    /// administrator.
    #[test]
    #[ignore]
    fn sticks_answer() {
        let bus = Smbus::new().expect("PawnIO or a chipset it knows");
        println!("ports: {}", bus.ports);
        for port in 0..bus.ports {
            if bus.ports > 1 {
                bus.run(c"ioctl_piix4_port_sel", &[port], &mut [0]);
            }
            for at in 0x50..0x58 {
                println!("{port} {at:02X}: {:02X?}", bus.read(at, 0, false));
            }
            for (name, found) in [
                ("Corsair", corsair(&bus).len()),
                ("Kingston DDR4", fury(&bus, false).iter().count()),
                ("Kingston DDR5", fury(&bus, true).iter().count()),
            ] {
                println!("{port} {name}: {found}");
            }
            // What Kingston's would say, for one that isn't known yet.
            for at in 0x60..0x68 {
                let word = |r| bus.read(at, r, true);
                println!(
                    "{port} {at:02X}: {:04X?}",
                    (0..10).map(word).collect::<Vec<_>>()
                );
            }
        }
    }
    /// Prints this PC's memory. Only asks Windows.
    #[test]
    #[ignore]
    fn this_pc() {
        for s in installed() {
            println!("{} DDR{} {:?}", s.name(), s.ddr, s.brand());
        }
        println!("PawnIO: {}", library().is_some());
    }
}
