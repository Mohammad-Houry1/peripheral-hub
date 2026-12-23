//! What mice and keyboards can do besides lights: DPI, polling rate, buttons and keys. Only the
//! commands, from public research on each model; HARDWARE.md has the sources. Which of them a model
//! has is in the support list. Logitech mice say it themselves; see devices/logitech.rs.
use crate::peripherals::{
    padded, razer, royuan,
    Packet::{self, *},
};
use serde::{Deserialize, Serialize};

/// What a button does. 1 to 5 are the mouse buttons left, right, middle, back and forward, and
/// `KEY` plus a HID number is a key.
pub const OFF: u16 = 0;
pub const LEFT: u16 = 1;
/// The next DPI stage.
pub const DPI: u16 = 6;
pub const UP: u16 = 7;
pub const DOWN: u16 = 8;
pub const KEY: u16 = 0x100;
/// Something only the maker's app knows, such as a macro.
pub const OTHER: u16 = 0xffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dial {
    /// In Hz.
    Polling,
    /// Milliseconds a button has to rest before it counts again.
    Debounce,
    /// Idle minutes until the mouse sleeps.
    Sleep,
    /// Whether the mouse straightens lines.
    Snap,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stages {
    pub stages: Vec<u16>,
    /// Which is on, if the mouse says.
    pub active: Option<usize>,
    /// The fewest and the most stages it can have.
    pub count: [usize; 2],
    pub least: u16,
    pub most: u16,
    pub step: u16,
    pub start: Vec<u16>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Knob {
    pub id: Dial,
    pub options: Vec<u16>,
    pub value: Option<u16>,
    pub start: u16,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Button {
    pub id: u16,
    /// Empty for keys, which are called what they did at first.
    pub name: String,
    pub does: u16,
    /// None if that isn't known.
    pub start: Option<u16>,
}
/// Everything that can be set on a mouse or keyboard, for its page.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Tuning {
    pub dpi: Option<Stages>,
    pub knobs: Vec<Knob>,
    pub buttons: Vec<Button>,
    /// What its buttons can do.
    pub does: Vec<u16>,
    /// It can't tell what is set, so this is what was last set here.
    pub silent: bool,
    pub note: &'static str,
}
/// What to change, or what was set before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    /// All stages, and which one is on.
    pub dpi: Option<(Vec<u16>, usize)>,
    pub knobs: Vec<(Dial, u16)>,
    pub buttons: Vec<(u16, u16)>,
}
/// Sends a packet and gives back the answer, which is empty for those without one.
pub type Ask<'a> = &'a dyn Fn(Packet) -> Option<Vec<u8>>;

/// How a mouse or keyboard takes its settings, as the support list names it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tuner {
    Razer(Razer),
    Asus(Asus),
    Steel(Steel),
    /// Keyboards that speak VIA's protocol, such as Keychron's.
    Via(Via),
    /// Keyboards on ROYUAN boards.
    Royuan(Royuan),
}
/// Each setting has the transaction number the mouse answers to for it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Razer {
    /// The highest DPI.
    most: u16,
    /// For mice that keep several stages, and for those with only one DPI.
    stages: Option<u8>,
    dpi: Option<u8>,
    polling: Option<RazerPolling>,
    sleep: Option<u8>,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct RazerPolling {
    id: u8,
    hertz: Vec<u16>,
    /// The command of mice made for more than 1000 Hz.
    #[serde(default)]
    fast: bool,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Asus {
    /// How many DPI stages it keeps.
    stages: u8,
    /// None if they can't be set safely.
    dpi: Option<AsusDpi>,
    /// The number of each button, in the order of the answer. 0 is none.
    #[serde(default = "asus_buttons")]
    buttons: Vec<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
struct AsusDpi {
    least: u16,
    most: u16,
    step: u16,
    /// Counts in steps of 100, not 50.
    #[serde(default)]
    double: bool,
}
fn asus_buttons() -> Vec<u8> {
    vec![0xf0, 0xf1, 0xf2, 0xe4, 0xe5, 0xe6, 0xe8, 0xe9]
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Steel {
    /// Sets all DPI stages at once, or one of two if there's a tail.
    dpi: Option<SteelDpi>,
    /// The command, and what 1000 Hz is; slower ones count up from there.
    polling: (Vec<u8>, u8),
    /// The command for all buttons, the bytes for each, and what they do at first.
    buttons: Option<(Vec<u8>, usize, Vec<u16>)>,
    /// Keeps what was set when the mouse is unplugged.
    save: Vec<u8>,
    /// Through a wireless receiver.
    #[serde(default)]
    air: bool,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct SteelDpi {
    set: Vec<u8>,
    scale: Scale,
    most: u16,
    /// What the first stage is called.
    #[serde(default)]
    first: u8,
    /// Bytes for each stage.
    #[serde(default = "one")]
    size: usize,
    /// Says which stages there are, not how many.
    #[serde(default)]
    flags: bool,
    /// For mice that take each of their two stages alone: what follows it.
    pair: Option<Vec<u8>>,
}
fn one() -> usize {
    1
}
/// How a SteelSeries sensor counts DPI.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Scale {
    /// Tables of the TrueMove Core and Air.
    Core,
    Air,
    /// Steps of 50, from 1.
    Fifty,
    /// Steps of 100, from 0.
    Hundred,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Via {
    rows: u8,
    cols: u8,
    /// The layer that is on under Windows.
    layer: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Royuan {
    /// The fastest polling rate.
    most: u16,
    /// Has the command in every firmware, not only since version 4.
    #[serde(default)]
    always: bool,
}
/// Every key a button can press, by its HID number.
pub fn keys() -> impl Iterator<Item = u16> {
    (0x04..=0x65).chain(0xe0..=0xe7).map(|k| KEY | k)
}
/// What a mouse button is called, by what it does at first.
pub fn button_name(start: u16, number: usize) -> String {
    let known = [
        (LEFT, "Left button"),
        (2, "Right button"),
        (3, "Wheel button"),
        (4, "Back button"),
        (5, "Forward button"),
        (DPI, "DPI button"),
        (UP, "Wheel up"),
        (DOWN, "Wheel down"),
    ];
    let name = known.iter().find(|k| k.0 == start);
    name.map_or(format!("Button {number}"), |k| k.1.into())
}
impl Tuning {
    /// Whether the device can take it, and why not.
    pub fn allows(&self, c: &Change) -> Result<(), &'static str> {
        let fits = |d: &Stages, x: &u16| {
            let whole = (d.least..=d.most).contains(x) && (x - d.least).is_multiple_of(d.step);
            // Ones from the maker's app may stay as they are.
            whole || d.stages.contains(x)
        };
        let dpi = c.dpi.as_ref().is_none_or(|(stages, active)| {
            self.dpi.as_ref().is_some_and(|d| {
                (d.count[0]..=d.count[1]).contains(&stages.len())
                    && *active < stages.len()
                    && stages.iter().all(|x| fits(d, x))
            })
        });
        let knobs = c.knobs.iter().all(|(id, value)| {
            let mut mine = self.knobs.iter();
            mine.any(|k| k.id == *id && k.options.contains(value))
        });
        let buttons = c
            .buttons
            .iter()
            .all(|(id, does)| self.does.contains(does) && self.buttons.iter().any(|b| b.id == *id));
        if !(dpi && knobs && buttons) {
            return Err("Unsupported setting.");
        }
        let clicks = |t: &Tuning| t.buttons.iter().any(|b| b.does == LEFT);
        let mut after = self.clone();
        after.put(c);
        if clicks(self) && !clicks(&after) {
            return Err("One button has to stay the left click.");
        }
        Ok(())
    }
    /// What it looks like after a change.
    pub fn put(&mut self, c: &Change) {
        if let (Some(d), Some((stages, active))) = (&mut self.dpi, &c.dpi) {
            d.stages = stages.clone();
            d.active = d.active.map(|_| *active);
        }
        for (id, value) in &c.knobs {
            for k in self.knobs.iter_mut().filter(|k| k.id == *id) {
                k.value = Some(*value);
            }
        }
        for (id, does) in &c.buttons {
            for b in self.buttons.iter_mut().filter(|b| b.id == *id) {
                b.does = *does;
            }
        }
    }
    /// Whether all of the change is set.
    pub fn has(&self, c: &Change) -> bool {
        let mut after = self.clone();
        after.put(c);
        after == *self
    }
}
impl Tuner {
    /// Asks what is set now. None if it doesn't answer.
    pub fn read(&self, ask: Ask) -> Option<Tuning> {
        match self {
            Tuner::Razer(d) => d.read(ask),
            Tuner::Asus(d) => d.read(ask),
            Tuner::Steel(d) => Some(d.known()),
            Tuner::Via(d) => d.read(ask),
            Tuner::Royuan(d) => d.read(ask),
        }
    }
    /// False if it didn't take something.
    pub fn write(&self, now: &Tuning, c: &Change, ask: Ask) -> bool {
        match self {
            Tuner::Razer(d) => d.write(now, c, ask),
            Tuner::Asus(d) => d.write(now, c, ask),
            Tuner::Steel(d) => d.write(now, c, ask),
            Tuner::Via(d) => d.write(c, ask),
            Tuner::Royuan(_) => c.knobs.iter().all(|(_, hertz)| {
                let code = (8000 / hertz).ilog2() as u8;
                ask(Feature(royuan(&[3, 0, code]))).is_some()
            }),
        }
    }
}
fn polling(hertz: &[u16], value: Option<u16>) -> Knob {
    Knob {
        id: Dial::Polling,
        options: hertz.into(),
        value,
        start: 1000,
    }
}
impl Razer {
    fn get(ask: Ask, id: u8, size: u8, class: u8, command: u8, args: &[u8]) -> Option<Vec<u8>> {
        let r = ask(razer(id, size, class, command, args))?;
        // 2 is "done".
        (r.len() > 88 && r[1] == 2).then(|| r[9..89].into())
    }
    fn read(&self, ask: Ask) -> Option<Tuning> {
        let get = |id, size, class, command, first: u8| {
            Self::get(ask, id, size, class, command, &[first])
        };
        let two = |a: &[u8]| u16::from_be_bytes([a[0], a[1]]);
        let dpi = |stages: Vec<u16>, active, most| Stages {
            active,
            count: [1, most],
            least: 100,
            most: self.most,
            step: 50,
            start: if most == 1 {
                vec![800]
            } else {
                vec![400, 800, 1600, 3200, 6400]
            },
            stages,
        };
        let mut t = Tuning::default();
        if let Some(id) = self.stages {
            let a = get(id, 0x26, 4, 0x86, 1)?;
            let count = Some(a[2] as usize).filter(|n| (1..=5).contains(n))?;
            let stages = a[3..].chunks(7).take(count).map(|s| two(&s[1..]));
            let active = (a[1] as usize).checked_sub(1).filter(|i| *i < count);
            t.dpi = Some(dpi(stages.collect(), active.or(Some(0)), 5));
        } else if let Some(id) = self.dpi {
            let a = get(id, 7, 4, 0x85, 0)?;
            t.dpi = Some(dpi(vec![two(&a[1..])], None, 1));
        }
        if let Some(p) = &self.polling {
            let (code, full) = if p.fast {
                (get(p.id, 1, 0, 0xc0, 0)?[1], 8000)
            } else {
                (get(p.id, 1, 0, 0x85, 0)?[0], 1000)
            };
            t.knobs
                .push(polling(&p.hertz, u16::checked_div(full, code.into())));
        }
        if let Some(id) = self.sleep {
            let seconds = two(&get(id, 2, 7, 0x83, 0)?);
            t.knobs.push(Knob {
                id: Dial::Sleep,
                options: vec![1, 2, 3, 4, 5, 10, 15],
                value: Some(seconds / 60),
                start: 5,
            });
        }
        Some(t)
    }
    fn write(&self, now: &Tuning, c: &Change, ask: Ask) -> bool {
        let set = |id, size, class, command, args: &[u8]| {
            Self::get(ask, id, size, class, command, args).is_some()
        };
        let dpi = c.dpi.as_ref().is_none_or(|(stages, active)| {
            if let Some(id) = self.stages {
                // Some number their stages from 0, others from 1.
                let Some(first) = Self::get(ask, id, 0x26, 4, 0x86, &[1]).map(|a| a[3].min(1))
                else {
                    return false;
                };
                let mut args = vec![1, *active as u8 + 1, stages.len() as u8];
                for (i, x) in stages.iter().enumerate() {
                    let [high, low] = x.to_be_bytes();
                    args.extend([i as u8 + first, high, low, high, low, 0, 0]);
                }
                return set(id, 0x26, 4, 6, &args);
            }
            let [high, low] = stages[0].to_be_bytes();
            let args = [1, high, low, high, low];
            now.dpi.is_some() && self.dpi.is_some_and(|id| set(id, 7, 4, 5, &args))
        });
        dpi && c.knobs.iter().all(|(id, value)| match (id, &self.polling) {
            (Dial::Polling, Some(p)) if p.fast => {
                let code = (8000 / value) as u8;
                // Razer's own app sends both.
                [0, 1].iter().all(|n| set(p.id, 2, 0, 0x40, &[*n, code]))
            }
            (Dial::Polling, Some(p)) => set(p.id, 1, 0, 5, &[(1000 / value) as u8]),
            (Dial::Sleep, _) => {
                let time = (value * 60).to_be_bytes();
                self.sleep.is_some_and(|id| set(id, 2, 7, 3, &time))
            }
            _ => false,
        })
    }
}
const ASUS_HERTZ: [u16; 4] = [125, 250, 500, 1000];
impl Asus {
    /// The answer, unless the mouse sleeps or says no.
    fn ask(ask: Ask, command: &[u8]) -> Option<Vec<u8>> {
        let r = ask(Write(padded(&[&[0], command].concat(), 65)))?;
        (r.len() >= 32 && r[..2] != [0xff, 0xaa]).then_some(r)
    }
    /// What a button code means, also as what a button does.
    fn does(code: u8, kind: u8) -> u16 {
        match (kind, code) {
            (_, 0xff) => OFF,
            (0, key) => KEY | key as u16,
            (_, 0xf0..=0xf2) => (code - 0xef).into(),
            (_, 0xe4 | 0xe1) => 4,
            (_, 0xe5 | 0xe2) => 5,
            (_, 0xe6) => DPI,
            (_, 0xe8) => UP,
            (_, 0xe9) => DOWN,
            _ => OTHER,
        }
    }
    fn name(code: u8, number: usize) -> String {
        let side = |n: u8| format!("Side button {}", (b'A' + n) as char);
        match code {
            0xe1 => "Right side, back".into(),
            0xe2 => "Right side, forward".into(),
            0xea..=0xef => side(code - 0xea),
            0xd0 => "Stick up".into(),
            0xd1 => "Stick down".into(),
            0xd2 => "Stick forward".into(),
            0xd3 => "Stick backward".into(),
            _ => button_name(Self::does(code, 1), number),
        }
    }
    fn read(&self, ask: Ask) -> Option<Tuning> {
        let r = Self::ask(ask, &[0x12, 4])?;
        let value = |i: usize| u16::from_le_bytes([r[4 + 2 * i], r[5 + 2 * i]]);
        let n = self.stages as usize;
        let dpi = self.dpi.map(|d| {
            let each = if d.double { 100 } else { 50 };
            let stages = (0..n).map(|i| value(i).saturating_add(1).saturating_mul(each));
            Stages {
                stages: stages.collect(),
                active: None,
                count: [n, n],
                least: d.least,
                most: d.most,
                step: d.step,
                start: [800, 1600, 3200, 6400][..n]
                    .iter()
                    .map(|x| d.most.min(*x))
                    .collect(),
            }
        });
        // One byte each: newer mice use the next one for something else.
        let low = |i: usize| r[4 + 2 * (n + i)] as u16;
        let debounce = |id, options, value| Knob {
            id,
            start: if id == Dial::Debounce { 12 } else { 0 },
            options,
            value: Some(value),
        };
        let knobs = vec![
            polling(&ASUS_HERTZ, ASUS_HERTZ.get(low(0) as usize & 7).copied()),
            debounce(
                Dial::Debounce,
                // Less makes some of them click twice.
                (3..=8).map(|x| x * 4).collect(),
                (low(1) + 1) * 4,
            ),
            debounce(Dial::Snap, vec![0, 1], low(2).min(1)),
        ];
        let mut buttons = vec![];
        for (group, codes) in self.buttons.chunks(12).enumerate() {
            let r = Self::ask(ask, &[0x12, 5, group as u8])?;
            for (i, &code) in codes.iter().enumerate().filter(|(_, c)| **c > 0) {
                buttons.push(Button {
                    id: code.into(),
                    name: Self::name(code, buttons.len() + 1),
                    does: Self::does(r[4 + 2 * i], r[5 + 2 * i]),
                    start: Some(Self::does(code, 1)).filter(|s| *s != OTHER),
                });
            }
        }
        // The keys it knows.
        let known = |k: &u16| matches!(k & 0xff, 0x04..=0x2c | 0x35 | 0x38 | 0x3a..=0x45 | 0x4a..=0x4c | 0x4e..=0x52 | 0x59..=0x61);
        Some(Tuning {
            dpi,
            knobs,
            buttons,
            does: (OFF..=DOWN).chain(keys().filter(known)).collect(),
            ..Default::default()
        })
    }
    fn write(&self, now: &Tuning, c: &Change, ask: Ask) -> bool {
        let mut commands: Vec<Vec<u8>> = vec![];
        if let (Some((stages, _)), Some(d), Some(before)) = (&c.dpi, self.dpi, &now.dpi) {
            let each = if d.double { 100 } else { 50 };
            for (i, x) in stages.iter().enumerate() {
                if before.stages.get(i) != Some(x) {
                    let [low, high] = (x / each - 1).to_le_bytes();
                    commands.push(vec![0x51, 0x31, i as u8, 0, low, high]);
                }
            }
        }
        for (id, value) in &c.knobs {
            let (field, value) = match id {
                Dial::Polling => (0, (value / 125).ilog2() as u8),
                Dial::Debounce => (1, (value / 4 - 1) as u8),
                Dial::Snap => (2, *value as u8),
                Dial::Sleep => return false,
            };
            commands.push(vec![0x51, 0x31, self.stages + field, 0, value]);
        }
        for (id, does) in &c.buttons {
            let (code, kind) = match *does {
                OFF => (0xff, 1),
                1..=3 => (0xef + *does as u8, 1),
                4..=6 => (0xe0 + *does as u8, 1),
                UP => (0xe8, 1),
                DOWN => (0xe9, 1),
                key => (key as u8, 0),
            };
            commands.push(vec![0x51, 0x21, 0, 0, *id as u8, 1, code, kind]);
        }
        commands.push(vec![0x50, 3]);
        commands.iter().all(|c| Self::ask(ask, c).is_some())
    }
}
/// What the TrueMove Core calls 200 DPI and up, and the Air 100 and up, in steps of 100.
const CORE: [u8; 84] = [
    4, 6, 8, 11, 13, 15, 18, 20, 22, 25, 27, 29, 32, 34, 36, 39, 41, 43, 46, 48, 50, 52, 55, 57,
    59, 62, 64, 66, 69, 71, 73, 76, 78, 80, 83, 85, 87, 90, 92, 94, 97, 99, 101, 104, 106, 108,
    111, 113, 115, 118, 120, 122, 125, 127, 129, 132, 134, 136, 139, 141, 143, 146, 148, 150, 153,
    155, 157, 160, 162, 164, 167, 169, 171, 173, 176, 178, 180, 183, 185, 188, 190, 192, 195, 197,
];
const AIR: [u8; 180] = [
    0, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 22, 23, 24, 25, 26, 27, 29, 30,
    31, 32, 33, 35, 37, 38, 39, 40, 41, 42, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 56, 57, 58, 59,
    60, 62, 63, 64, 65, 66, 68, 69, 70, 71, 72, 74, 75, 76, 77, 78, 80, 81, 82, 83, 84, 86, 87, 88,
    89, 90, 92, 93, 94, 95, 96, 98, 99, 100, 101, 102, 104, 105, 106, 107, 108, 110, 111, 112, 113,
    114, 116, 117, 118, 119, 120, 122, 123, 124, 125, 126, 128, 129, 130, 131, 132, 134, 135, 136,
    137, 138, 140, 141, 142, 143, 144, 146, 147, 148, 149, 150, 152, 153, 154, 155, 156, 158, 159,
    160, 161, 162, 164, 165, 166, 167, 168, 170, 171, 172, 173, 174, 176, 177, 178, 179, 180, 181,
    182, 183, 184, 185, 186, 187, 188, 189, 191, 192, 194, 195, 196, 197, 198, 199, 201, 202, 203,
    204, 205, 207, 208, 209, 210, 211, 213, 214,
];
impl Scale {
    fn least(self) -> u16 {
        match self {
            Scale::Core => 200,
            Scale::Fifty => 50,
            _ => 100,
        }
    }
    fn step(self) -> u16 {
        self.least().min(100)
    }
    fn code(self, dpi: u16) -> u16 {
        let at = (dpi - self.least()) / self.step();
        match self {
            Scale::Core => CORE[at as usize].into(),
            Scale::Air => AIR[at as usize].into(),
            Scale::Fifty => at + 1,
            Scale::Hundred => at,
        }
    }
}
impl Steel {
    /// What it can do, with the values it has when it's new.
    fn known(&self) -> Tuning {
        let dpi = self.dpi.as_ref().map(|d| {
            let start = if d.pair.is_some() || d.scale == Scale::Core {
                vec![800, 1600]
            } else {
                vec![400, 800, 1200, 2400, 3200]
            };
            Stages {
                stages: start.clone(),
                active: d.pair.is_none().then_some(0),
                count: if d.pair.is_some() { [2, 2] } else { [1, 5] },
                least: d.scale.least(),
                most: d.most,
                step: d.scale.step(),
                start,
            }
        });
        let layout = self.buttons.iter().flat_map(|b| &b.2).enumerate();
        let buttons: Vec<_> = layout
            .map(|(i, &start)| Button {
                id: i as u16 + 1,
                name: button_name(start, i + 1),
                does: start,
                start: Some(start),
            })
            .collect();
        Tuning {
            dpi,
            knobs: vec![polling(&ASUS_HERTZ, None)],
            does: if buttons.is_empty() {
                vec![]
            } else {
                (OFF..=DOWN).chain(keys()).collect()
            },
            buttons,
            silent: true,
            note: "",
        }
    }
    fn write(&self, now: &Tuning, c: &Change, ask: Ask) -> bool {
        let mut commands: Vec<Vec<u8>> = vec![];
        if let (Some((stages, active)), Some(d)) = (&c.dpi, &self.dpi) {
            let codes = stages.iter().map(|x| d.scale.code(*x).to_le_bytes());
            if let Some(tail) = &d.pair {
                for (i, code) in codes.enumerate() {
                    commands.push([&d.set[..], &[i as u8 + 1, code[0]], tail].concat());
                }
            } else {
                let count = stages.len() as u8;
                let count = if d.flags { (1 << count) - 1 } else { count };
                let head = [&d.set[..], &[count, d.first + *active as u8]].concat();
                let codes = codes.flat_map(|code| code[..d.size].to_vec());
                commands.push(head.into_iter().chain(codes).collect());
            }
        }
        if let (false, Some((set, size, _))) = (c.buttons.is_empty(), &self.buttons) {
            let mut after = now.clone();
            after.put(c);
            let key = if *size == 2 { 0x33 } else { 0x51 };
            let each = after.buttons.iter().flat_map(|b| {
                let does = match b.does {
                    DPI => [0x30, 0],
                    UP => [0x31, 0],
                    DOWN => [0x32, 0],
                    n if n >= KEY => [key, n as u8],
                    n => [n as u8, 0],
                };
                padded(&does, *size)
            });
            commands.push(set.iter().copied().chain(each).collect());
        }
        for (_, hertz) in &c.knobs {
            let (set, full) = &self.polling;
            let code = full + (1000 / hertz).ilog2() as u8;
            commands.push([&set[..], &[code]].concat());
        }
        commands.push(self.save.clone());
        commands.iter().all(|c| {
            let mut p = padded(&[&[0], &c[..]].concat(), 65);
            p[1] |= if self.air { 0x40 } else { 0 };
            ask(Tell(p)).is_some()
        })
    }
}
impl Via {
    fn ask(ask: Ask, command: &[u8]) -> Option<Vec<u8>> {
        let r = ask(Write(padded(&[&[0], command].concat(), 33)))?;
        (r.len() == 32 && r[0] == command[0]).then_some(r)
    }
    fn read(&self, ask: Ask) -> Option<Tuning> {
        if Self::ask(ask, &[0x11])?[1] <= self.layer {
            return None;
        }
        let size = 2 * self.rows as usize * self.cols as usize;
        let mut map = vec![];
        while map.len() < size {
            // As much as fits in an answer.
            let part = (size - map.len()).min(28);
            let [high, low] = ((self.layer as usize * size + map.len()) as u16).to_be_bytes();
            let r = Self::ask(ask, &[0x12, high, low, part as u8])?;
            map.extend_from_slice(&r[4..4 + part]);
        }
        let does = |code| match code {
            0 => OFF,
            0x04..=0x65 | 0xe0..=0xe7 => KEY | code,
            _ => OTHER,
        };
        let buttons = map.chunks(2).enumerate().map(|(i, code)| Button {
            id: (((i / self.cols as usize) << 8) | (i % self.cols as usize)) as u16,
            name: String::new(),
            does: does(u16::from_be_bytes([code[0], code[1]])),
            start: None,
        });
        Some(Tuning {
            buttons: buttons.collect(),
            does: [OFF].into_iter().chain(keys()).collect(),
            ..Default::default()
        })
    }
    fn write(&self, c: &Change, ask: Ask) -> bool {
        c.buttons.iter().all(|(id, does)| {
            let [row, col] = id.to_be_bytes();
            // A key's code is its HID number, and 0 is nothing.
            let set = [5, self.layer, row, col, 0, *does as u8];
            Self::ask(ask, &set).is_some_and(|r| r[..6] == set)
        })
    }
}
impl Royuan {
    fn read(&self, ask: Ask) -> Option<Tuning> {
        let r = ask(Feature(royuan(&[0x8f])))?;
        let version = u16::from_le_bytes([*r.get(7)?, *r.get(8)?]);
        if !self.always && version < 0x400 {
            return Some(Tuning {
                note: "This keyboard's firmware can't change its polling rate.",
                ..Default::default()
            });
        }
        let code = *ask(Feature(royuan(&[0x83])))?.get(2)?;
        let all = [125, 250, 500, 1000, 2000, 4000, 8000];
        let options: Vec<_> = all.into_iter().filter(|x| *x <= self.most).collect();
        Some(Tuning {
            knobs: vec![polling(&options, 8000u16.checked_shr(code.into()))],
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn tuner(json: &str) -> Tuner {
        serde_json::from_str(json).unwrap()
    }
    fn bytes(p: &Packet) -> &[u8] {
        match p {
            Write(p) | Feature(p) | Tell(p) => p,
            _ => panic!("{p:?}"),
        }
    }
    fn buttons(list: &[(u16, u16)]) -> Change {
        Change {
            buttons: list.into(),
            ..Default::default()
        }
    }
    fn knob(id: Dial, value: u16) -> Change {
        Change {
            knobs: vec![(id, value)],
            ..Default::default()
        }
    }
    fn dpi(stages: &[u16], active: usize) -> Change {
        Change {
            dpi: Some((stages.into(), active)),
            ..Default::default()
        }
    }

    /// Keeps the arguments of each Razer command, and answers as a mouse does.
    #[derive(Default)]
    struct RazerMouse(RefCell<std::collections::HashMap<(u8, u8), Vec<u8>>>);
    impl RazerMouse {
        fn answer(&self, p: Packet) -> Option<Vec<u8>> {
            let Feature(mut p) = p else { panic!() };
            assert_eq!(p[3..89].iter().fold(0, |a, b| a ^ b), p[89]);
            let (class, command) = (p[7], p[8]);
            p[1] = 2;
            if command >= 0x80 {
                match self.0.borrow().get(&(class, command & 0x7f)) {
                    Some(args) => p[9..89].copy_from_slice(args),
                    // Not supported.
                    None => p[1] = 5,
                }
            } else {
                let args = p[9..89].to_vec();
                self.0.borrow_mut().insert((class, command), args);
            }
            Some(p)
        }
        fn knows(&self, class: u8, command: u8, args: &[u8]) {
            let args = padded(args, 80);
            self.0.borrow_mut().insert((class, command), args);
        }
    }
    #[test]
    fn razer_stages() {
        let viper = tuner(
            r#"{"razer":{"most":30000,"stages":31,"polling":{"id":31,"hertz":[125,500,1000]},"sleep":31}}"#,
        );
        let mouse = RazerMouse::default();
        let ask = |p| mouse.answer(p);
        // Asleep: it answers nothing, so there's nothing to show.
        assert_eq!(viper.read(&|_| None), None);
        // 400 and 3000 DPI, the second is on. These stages are numbered from 1.
        mouse.knows(
            4,
            6,
            &[
                1, 2, 2, 1, 1, 0x90, 1, 0x90, 0, 0, 2, 0x0b, 0xb8, 0x0b, 0xb8, 0, 0,
            ],
        );
        mouse.knows(0, 5, &[2]);
        mouse.knows(7, 3, &[0x01, 0x2c]);
        let now = viper.read(&ask).unwrap();
        let stages = now.dpi.clone().unwrap();
        assert_eq!((stages.stages, stages.active), (vec![400, 3000], Some(1)));
        assert_eq!((stages.count, stages.most), ([1, 5], 30000));
        let values = now.knobs.iter().map(|k| (k.id, k.value));
        assert_eq!(
            values.collect::<Vec<_>>(),
            [(Dial::Polling, Some(500)), (Dial::Sleep, Some(5))]
        );
        assert!(viper.write(&now, &dpi(&[800, 1600, 12800], 0), &ask));
        assert_eq!(
            mouse.0.borrow()[&(4, 6)][..24],
            [
                1, 1, 3, 1, 3, 0x20, 3, 0x20, 0, 0, 2, 6, 0x40, 6, 0x40, 0, 0, 3, 0x32, 0, 0x32, 0,
                0, 0
            ]
        );
        assert!(viper.write(&now, &knob(Dial::Polling, 1000), &ask));
        assert_eq!(mouse.0.borrow()[&(0, 5)][..2], [1, 0]);
        assert!(viper.write(&now, &knob(Dial::Sleep, 15), &ask));
        assert_eq!(mouse.0.borrow()[&(7, 3)][..2], [3, 0x84]);
        assert!(viper.read(&ask).unwrap().has(&dpi(&[800, 1600, 12800], 0)));
        // A mouse that says no.
        let no = |p: Packet| {
            let mut p = bytes(&p).to_vec();
            p[1] = 3;
            Some(p)
        };
        assert!(!viper.write(&now, &knob(Dial::Sleep, 15), &no));
    }
    #[test]
    fn razer_single_dpi_and_fast_polling() {
        let basilisk = tuner(
            r#"{"razer":{"most":16000,"dpi":63,"polling":{"id":31,"hertz":[125,500,1000,2000,4000,8000],"fast":true}}}"#,
        );
        let mouse = RazerMouse::default();
        let ask = |p| mouse.answer(p);
        mouse.knows(4, 5, &[1, 7, 8, 7, 8]);
        mouse.knows(0, 0x40, &[0, 8]);
        let now = basilisk.read(&ask).unwrap();
        let stages = now.dpi.clone().unwrap();
        assert_eq!((stages.stages, stages.count), (vec![1800], [1, 1]));
        assert_eq!(now.knobs[0].value, Some(1000));
        let sent = RefCell::new(vec![]);
        let ask = |p: Packet| {
            sent.borrow_mut().push(bytes(&p)[..14].to_vec());
            mouse.answer(p)
        };
        assert!(basilisk.write(&now, &knob(Dial::Polling, 8000), &ask));
        assert!(basilisk.write(&now, &dpi(&[800], 0), &ask));
        assert_eq!(
            *sent.borrow(),
            [
                [0, 0, 31, 0, 0, 0, 2, 0, 0x40, 0, 1, 0, 0, 0],
                [0, 0, 31, 0, 0, 0, 2, 0, 0x40, 1, 1, 0, 0, 0],
                [0, 0, 63, 0, 0, 0, 7, 4, 5, 1, 3, 0x20, 3, 0x20],
            ]
        );
    }
    #[test]
    fn asus_settings_and_buttons() {
        let gladius = tuner(
            r#"{"asus":{"stages":2,"dpi":{"least":100,"most":12000,"step":100,"double":true}}}"#,
        );
        let sent = RefCell::new(vec![]);
        let ask = |p: Packet| {
            let p = bytes(&p)[1..].to_vec();
            assert_eq!(p.len(), 64);
            sent.borrow_mut().push(p[..8].to_vec());
            let mut r = vec![0; 64];
            r[..2].copy_from_slice(&p[..2]);
            match (p[0], p[1]) {
                // 800 and 1600 DPI, 1000 Hz, 12 ms, no straight lines.
                (0x12, 4) => r[4..14].copy_from_slice(&[7, 0, 15, 0, 3, 0, 2, 0, 0, 0]),
                // The DPI button types F5, and forward is off.
                (0x12, 5) => r[4..20].copy_from_slice(&[
                    0xf0, 1, 0xf1, 1, 0xf2, 1, 0xe4, 1, 0xff, 1, 0x3e, 0, 0xe8, 1, 0xe9, 1,
                ]),
                _ => {}
            }
            Some(r)
        };
        let now = gladius.read(&ask).unwrap();
        let stages = now.dpi.clone().unwrap();
        assert_eq!((stages.stages, stages.count), (vec![800, 1600], [2, 2]));
        let values: Vec<_> = now.knobs.iter().map(|k| (k.id, k.value)).collect();
        assert_eq!(
            values,
            [
                (Dial::Polling, Some(1000)),
                (Dial::Debounce, Some(12)),
                (Dial::Snap, Some(0))
            ]
        );
        let does: Vec<_> = now.buttons.iter().map(|b| b.does).collect();
        assert_eq!(does, [1, 2, 3, 4, OFF, KEY | 0x3e, UP, DOWN]);
        assert_eq!(now.buttons[5].start, Some(DPI));
        sent.borrow_mut().clear();
        let change = Change {
            dpi: Some((vec![800, 3200], 0)),
            knobs: vec![(Dial::Polling, 500), (Dial::Debounce, 16), (Dial::Snap, 1)],
            buttons: vec![(0xe5, 5), (0xe6, DPI), (0xe4, KEY | 4), (0xf2, OFF)],
        };
        assert!(gladius.write(&now, &change, &ask));
        assert_eq!(
            *sent.borrow(),
            [
                // Only the stage that changed.
                [0x51, 0x31, 1, 0, 31, 0, 0, 0],
                [0x51, 0x31, 2, 0, 2, 0, 0, 0],
                [0x51, 0x31, 3, 0, 3, 0, 0, 0],
                [0x51, 0x31, 4, 0, 1, 0, 0, 0],
                [0x51, 0x21, 0, 0, 0xe5, 1, 0xe5, 1],
                [0x51, 0x21, 0, 0, 0xe6, 1, 0xe6, 1],
                [0x51, 0x21, 0, 0, 0xe4, 1, 4, 0],
                [0x51, 0x21, 0, 0, 0xf2, 1, 0xff, 1],
                [0x50, 3, 0, 0, 0, 0, 0, 0],
            ]
        );
        // Asleep behind its receiver.
        let asleep = |_| Some(padded(&[0xff, 0xaa], 64));
        assert_eq!(gladius.read(&asleep), None);
        assert!(!gladius.write(&now, &change, &asleep));
    }
    #[test]
    fn steelseries_sets_all_buttons_at_once() {
        let aerox = tuner(
            r#"{"steel":{"dpi":{"set":[45],"scale":"air","most":18000},"polling":[[43],0],"buttons":[[42],5,[1,2,3,4,5,6,7,8]],"save":[17,0],"air":true}}"#,
        );
        let mut now = aerox.read(&|_| panic!("it can't tell")).unwrap();
        assert!(now.silent);
        assert_eq!(now.knobs[0].value, None);
        let sent = RefCell::new(vec![]);
        let ask = |p: Packet| {
            assert!(matches!(p, Tell(_)));
            sent.borrow_mut().push(bytes(&p).to_vec());
            Some(vec![])
        };
        // What was set before stays when another button changes.
        now.put(&buttons(&[(5, KEY | 0x3a)]));
        assert!(aerox.write(&now, &buttons(&[(4, OFF)]), &ask));
        assert!(aerox.write(&now, &dpi(&[400, 18000], 1), &ask));
        assert!(aerox.write(&now, &knob(Dial::Polling, 125), &ask));
        let sent = sent.borrow();
        assert_eq!(sent[0].len(), 65);
        assert_eq!(sent[0][..12], [0, 0x6a, 1, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
        assert_eq!(
            sent[0][17..32],
            [0, 0, 0, 0, 0, 0x51, 0x3a, 0, 0, 0, 0x30, 0, 0, 0, 0]
        );
        assert_eq!(sent[0][32..42], [0x31, 0, 0, 0, 0, 0x32, 0, 0, 0, 0]);
        assert_eq!(sent[1][..3], [0, 0x51, 0]);
        assert_eq!(sent[2][..7], [0, 0x6d, 2, 1, 4, 0xd6, 0]);
        assert_eq!(sent[4][..4], [0, 0x6b, 3, 0]);
        assert_eq!(sent.len(), 6);
    }
    #[test]
    fn other_steelseries_dpi() {
        let first = |json: &str, change: &Change| {
            let t = tuner(json);
            let sent = RefCell::new(vec![]);
            let ask = |p: Packet| {
                sent.borrow_mut().push(bytes(&p)[1..12].to_vec());
                Some(vec![])
            };
            assert!(t.write(&t.read(&ask).unwrap(), change, &ask));
            sent.into_inner()
        };
        // The Sensei Ten names its stages in flags, two bytes each.
        let ten = r#"{"steel":{"dpi":{"set":[85,0],"scale":"fifty","most":18000,"first":1,"size":2,"flags":true},"polling":[[84,0],1],"save":[89,0]}}"#;
        assert_eq!(
            first(ten, &dpi(&[50, 18000, 800], 2))[0],
            [0x55, 0, 7, 3, 1, 0, 0x68, 1, 16, 0, 0]
        );
        // The Rival 310 takes its two stages apart.
        let rival = r#"{"steel":{"dpi":{"set":[83,0],"scale":"hundred","most":12000,"pair":[0,66]},"polling":[[84,0],1],"save":[89,0]}}"#;
        let sent = first(rival, &dpi(&[800, 12000], 0));
        assert_eq!(sent[0][..6], [0x53, 0, 1, 7, 0, 0x42]);
        assert_eq!(sent[1][..6], [0x53, 0, 2, 0x77, 0, 0x42]);
        assert_eq!(sent[2][..2], [0x59, 0]);
        let core = r#"{"steel":{"dpi":{"set":[11,0],"scale":"core","most":8500,"first":1},"polling":[[4,0],1],"save":[9,0]}}"#;
        assert_eq!(
            first(core, &dpi(&[200, 8500], 0))[0][..6],
            [0x0b, 0, 2, 1, 4, 0xc5]
        );
    }
    #[test]
    fn via_keys() {
        let q1 = tuner(r#"{"via":{"rows":2,"cols":16,"layer":2}}"#);
        // Layer 2 starts at 128. Caps Lock is a plain key, 0x5221 is one of the keyboard's own.
        let memory = RefCell::new(vec![0u8; 256]);
        memory.borrow_mut()[128..134].copy_from_slice(&[0, 0x39, 0x52, 0x21, 0, 0xe0]);
        memory.borrow_mut()[190..192].copy_from_slice(&[0, 0x2c]);
        let ask = |p: Packet| {
            let Write(p) = p else { panic!() };
            assert_eq!(p.len(), 33);
            let mut r = p[1..].to_vec();
            match r[0] {
                0x11 => r[1] = 4,
                0x12 => {
                    let at = u16::from_be_bytes([r[1], r[2]]) as usize;
                    let n = r[3] as usize;
                    r[4..4 + n].copy_from_slice(&memory.borrow()[at..at + n]);
                }
                5 => {
                    let at = 2 * (r[1] as usize * 32 + r[2] as usize * 16 + r[3] as usize);
                    memory.borrow_mut()[at..at + 2].copy_from_slice(&r[4..6]);
                }
                other => panic!("{other}"),
            }
            Some(r)
        };
        let now = q1.read(&ask).unwrap();
        assert_eq!(now.buttons.len(), 32);
        assert_eq!((now.buttons[0].id, now.buttons[0].does), (0, KEY | 0x39));
        assert_eq!(now.buttons[1].does, OTHER);
        assert_eq!(
            (now.buttons[31].id, now.buttons[31].does),
            (0x10f, KEY | 0x2c)
        );
        let change = buttons(&[(0, KEY | 0xe0), (0x10f, OFF)]);
        assert!(q1.write(&now, &change, &ask));
        assert_eq!(memory.borrow()[128..130], [0, 0xe0]);
        assert_eq!(memory.borrow()[190..192], [0, 0]);
        assert!(q1.read(&ask).unwrap().has(&change));
        // One with fewer layers isn't the keyboard of the list.
        let other = |p: Packet| Some(padded(&[bytes(&p)[1], 2], 32));
        assert_eq!(q1.read(&other), None);
    }
    #[test]
    fn royuan_polling() {
        let board = tuner(r#"{"royuan":{"most":8000}}"#);
        let version = RefCell::new([7, 4]);
        let sent = RefCell::new(vec![]);
        let ask = |p: Packet| {
            let Feature(p) = p else { panic!() };
            sent.borrow_mut().push(p[1..9].to_vec());
            Some(match p[1] {
                0x8f => {
                    let [low, high] = *version.borrow();
                    vec![0x8f, 1, 2, 3, 4, 0, 0, low, high]
                }
                0x83 => vec![0x83, 0, 3],
                _ => vec![],
            })
        };
        let now = board.read(&ask).unwrap();
        assert_eq!(now.knobs[0].value, Some(1000));
        assert_eq!(
            now.knobs[0].options,
            [125, 250, 500, 1000, 2000, 4000, 8000]
        );
        sent.borrow_mut().clear();
        assert!(board.write(&now, &knob(Dial::Polling, 8000), &ask));
        assert_eq!(*sent.borrow(), [[3, 0, 0, 0, 0, 0, 0, 0xfc]]);
        // Older firmware doesn't have the command.
        *version.borrow_mut() = [9, 3];
        assert!(board.read(&ask).unwrap().knobs.is_empty());
        let always = tuner(r#"{"royuan":{"most":8000,"always":true}}"#);
        assert_eq!(always.read(&ask).unwrap().knobs.len(), 1);
    }
    #[test]
    fn only_what_the_device_can_do_is_sent() {
        let button = |id, does| Button {
            id,
            name: String::new(),
            does,
            start: None,
        };
        let now = Tuning {
            dpi: Some(Stages {
                stages: vec![800, 1234],
                active: None,
                count: [1, 3],
                least: 100,
                most: 16000,
                step: 50,
                start: vec![800],
            }),
            knobs: vec![Knob {
                id: Dial::Polling,
                options: vec![500, 1000],
                value: None,
                start: 1000,
            }],
            buttons: vec![button(1, LEFT), button(2, 2), button(9, OTHER)],
            does: vec![OFF, LEFT, 2],
            ..Default::default()
        };
        let ok = |c: Change| now.allows(&c).is_ok();
        assert!(ok(dpi(&[100, 16000, 850], 2)));
        // Set in the maker's app, so it may stay.
        assert!(ok(dpi(&[400, 1234], 0)));
        for wrong in [
            dpi(&[], 0),
            dpi(&[800; 4], 0),
            dpi(&[800], 1),
            dpi(&[50], 0),
            dpi(&[16050], 0),
            dpi(&[825], 0),
            knob(Dial::Polling, 8000),
            knob(Dial::Sleep, 5),
            buttons(&[(3, LEFT)]),
            buttons(&[(2, DPI)]),
            // Nothing would be left to click with.
            buttons(&[(1, OFF)]),
        ] {
            assert!(!ok(wrong.clone()), "{wrong:?}");
        }
        assert!(ok(buttons(&[(1, 2), (2, LEFT)])));
        let mut after = now.clone();
        let change = Change {
            dpi: Some((vec![400], 0)),
            knobs: vec![(Dial::Polling, 500)],
            buttons: vec![(2, OFF)],
        };
        assert!(!after.has(&change));
        after.put(&change);
        assert!(after.has(&change));
        // A keyboard has no left click to lose.
        let mut keys = now.clone();
        keys.buttons = vec![button(1, KEY | 4)];
        assert!(keys.allows(&buttons(&[(1, OFF)])).is_ok());
    }
}
