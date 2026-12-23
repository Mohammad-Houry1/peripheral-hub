//! The fans of graphics cards: NVIDIA's through NVML, which comes with the driver, and AMD's to look
//! at only. Changing a speed takes administrator rights. So the app starts itself once more as a
//! helper with those rights, which follows the app's settings and ends with it.
use super::bus::{amd_sensors, library};
use crate::{
    model::{Fans, FAN_HEAT},
    peripherals::between,
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{c_char, c_void, CStr},
    mem,
    path::Path,
    ptr,
    sync::{Mutex, OnceLock},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED, HANDLE, WAIT_TIMEOUT},
    System::{LibraryLoader::GetProcAddress, Threading::*},
    UI::{Shell::*, WindowsAndMessaging::GetForegroundWindow},
};

type Card = *mut c_void;
/// nvmlFanSpeedInfo_t.
#[repr(C)]
struct Rpm {
    version: u32,
    fan: u32,
    speed: u32,
}
/// Every function answers 0 if it worked.
struct Nvml {
    count: unsafe extern "C" fn(*mut u32) -> i32,
    card: unsafe extern "C" fn(u32, *mut Card) -> i32,
    name: unsafe extern "C" fn(Card, *mut c_char, u32) -> i32,
    heat: unsafe extern "C" fn(Card, i32, *mut u32) -> i32,
    fans: unsafe extern "C" fn(Card, *mut u32) -> i32,
    percent: unsafe extern "C" fn(Card, u32, *mut u32) -> i32,
    /// Only newer drivers have these.
    rpm: Option<unsafe extern "C" fn(Card, *mut Rpm) -> i32>,
    policy: Option<unsafe extern "C" fn(Card, u32, *mut u32) -> i32>,
    limits: Option<unsafe extern "C" fn(Card, *mut u32, *mut u32) -> i32>,
    set: Option<unsafe extern "C" fn(Card, u32, u32) -> i32>,
    reset: Option<unsafe extern "C" fn(Card, u32) -> i32>,
}
// The fields say what each one is.
#[allow(clippy::missing_transmute_annotations)]
fn nvml() -> Option<&'static Nvml> {
    static NVML: OnceLock<Option<Nvml>> = OnceLock::new();
    NVML.get_or_init(|| unsafe {
        let dll = library("nvml.dll")?;
        let get = |name: &CStr| GetProcAddress(dll, name.as_ptr().cast());
        let init: unsafe extern "C" fn() -> i32 = mem::transmute(get(c"nvmlInit_v2")?);
        let nvml = Nvml {
            count: mem::transmute(get(c"nvmlDeviceGetCount_v2")?),
            card: mem::transmute(get(c"nvmlDeviceGetHandleByIndex_v2")?),
            name: mem::transmute(get(c"nvmlDeviceGetName")?),
            heat: mem::transmute(get(c"nvmlDeviceGetTemperature")?),
            fans: mem::transmute(get(c"nvmlDeviceGetNumFans")?),
            percent: mem::transmute(get(c"nvmlDeviceGetFanSpeed_v2")?),
            rpm: mem::transmute(get(c"nvmlDeviceGetFanSpeedRPM")),
            policy: mem::transmute(get(c"nvmlDeviceGetFanControlPolicy_v2")),
            limits: mem::transmute(get(c"nvmlDeviceGetMinMaxFanSpeed")),
            set: mem::transmute(get(c"nvmlDeviceSetFanSpeed_v2")),
            reset: mem::transmute(get(c"nvmlDeviceSetDefaultFanSpeed_v2")),
        };
        (init() == 0).then_some(nvml)
    })
    .as_ref()
}
/// What a function writes to its last argument.
fn got(ask: impl FnOnce(*mut u32) -> i32) -> Option<u32> {
    let mut value = 0;
    (ask(&mut value) == 0).then_some(value)
}
/// An NVIDIA card with fans.
struct Nvidia {
    nvml: &'static Nvml,
    card: Card,
    fans: u32,
}
impl Nvidia {
    fn all() -> Vec<Self> {
        let Some(nvml) = nvml() else { return vec![] };
        let count = got(|n| unsafe { (nvml.count)(n) }).unwrap_or(0);
        let open = |i| {
            let mut card = ptr::null_mut();
            let found = unsafe { (nvml.card)(i, &mut card) } == 0;
            let fans = found.then(|| got(|n| unsafe { (nvml.fans)(card, n) }))??;
            (fans > 0).then_some(Self { nvml, card, fans })
        };
        (0..count).filter_map(open).collect()
    }
    fn heat(&self) -> Option<u32> {
        got(|t| unsafe { (self.nvml.heat)(self.card, 0, t) })
    }
    /// The slowest its fans go in percent. None if they can't be set.
    fn lowest(&self) -> Option<u8> {
        let (limits, _, _) = (self.nvml.limits?, self.nvml.set?, self.nvml.reset?);
        let mut most = 0;
        let least = got(|least| unsafe { limits(self.card, least, &mut most) })?;
        Some(least.min(100) as u8)
    }
    fn set(&self, percent: u8) -> bool {
        let set = |fan| {
            let set = self.nvml.set?;
            Some(unsafe { set(self.card, fan, percent.into()) } == 0)
        };
        (0..self.fans).all(|fan| set(fan) == Some(true))
    }
    fn give_back(&self) {
        if let Some(reset) = self.nvml.reset {
            for fan in 0..self.fans {
                unsafe { reset(self.card, fan) };
            }
        }
    }
    fn reading(&self) -> CardFans {
        let mut name = [0; 96];
        let named = unsafe { (self.nvml.name)(self.card, name.as_mut_ptr(), 95) } == 0;
        let text = unsafe { CStr::from_ptr(name.as_ptr()) }.to_string_lossy();
        let fan = |fan| Fan {
            percent: got(|p| unsafe { (self.nvml.percent)(self.card, fan, p) }),
            rpm: self.nvml.rpm.and_then(|rpm| {
                let mut info = Rpm {
                    version: mem::size_of::<Rpm>() as u32 | 1 << 24,
                    fan,
                    speed: 0,
                };
                (unsafe { rpm(self.card, &mut info) } == 0).then_some(info.speed)
            }),
        };
        let manual = |fan| {
            let policy = self.nvml.policy?;
            got(|p| unsafe { policy(self.card, fan, p) })
        };
        CardFans {
            name: if named {
                text.into()
            } else {
                "Graphics card".into()
            },
            heat: self.heat(),
            fans: (0..self.fans).map(fan).collect(),
            manual: (0..self.fans).any(|fan| manual(fan) == Some(1)),
            lowest: self.lowest(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Fan {
    percent: Option<u32>,
    rpm: Option<u32>,
}
#[derive(Debug, Serialize)]
pub struct CardFans {
    name: String,
    heat: Option<u32>,
    fans: Vec<Fan>,
    /// A program holds them at a speed.
    manual: bool,
    /// The slowest they go in percent. None if the app can't set them.
    lowest: Option<u8>,
}
/// Every card with fans, and how they're doing. Changes nothing.
pub fn read() -> Vec<CardFans> {
    let mut list: Vec<_> = Nvidia::all().iter().map(Nvidia::reading).collect();
    for (name, [heat, rpm, percent]) in amd_sensors() {
        if rpm.is_some() || percent.is_some() {
            list.push(CardFans {
                name,
                heat,
                fans: vec![Fan { percent, rpm }],
                manual: false,
                lowest: None,
            });
        }
    }
    list
}

/// How fast the fans should turn at this temperature.
fn speed(f: &Fans, heat: u32, lowest: u8) -> u8 {
    let heat = heat.min(200) as u16;
    let points: Vec<_> = FAN_HEAT.into_iter().zip(f.curve.iter().copied()).collect();
    let chosen = if f.by_heat {
        between(heat, &points)
    } else {
        f.speed
    };
    // A hot card is cooled whatever was chosen.
    let safe = if heat > 70 {
        between(heat, &[(70, 40), (85, 100)])
    } else {
        0
    };
    chosen.max(safe).max(lowest).min(100)
}
/// The temperature to go by, which only drops once it's 3 degrees cooler, so that the fans don't
/// keep changing.
fn settled(held: Option<u32>, now: u32) -> u32 {
    held.map_or(now, |held| held.clamp(now, now + 3))
}
/// The fan settings in the app's settings. Only reads: the helper must not write where any program
/// can put a link.
fn wanted(settings: &[u8]) -> Option<Fans> {
    #[derive(Deserialize)]
    struct Settings {
        #[serde(default)]
        fans: Fans,
    }
    let mut fans = serde_json::from_slice::<Settings>(settings).ok()?.fans;
    fans.fix();
    Some(fans)
}

/// Lets the cards decide again when the helper ends.
// ponytail: ending it in Task Manager skips this, and the last speed stays until the app sets or
// releases the fans again; a Windows service could watch over it.
struct GiveBack<'a>(&'a [Nvidia]);
impl Drop for GiveBack<'_> {
    fn drop(&mut self) {
        self.0.iter().for_each(Nvidia::give_back);
    }
}
/// The helper: sets the fans until the app with this process ID ends or turns them off.
/// Its exit code is 0 unless something failed.
pub fn helper(app: u32, settings: &Path) -> i32 {
    let app = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, app) };
    if app.is_null() {
        return 1;
    }
    let mut cards = Nvidia::all();
    cards.retain(|c| c.lowest().is_some());
    if cards.is_empty() {
        return 2;
    }
    let _back = GiveBack(&cards);
    // Signing out ends the app before the helper, which leaves time to do that.
    unsafe { SetProcessShutdownParameters(0x100, 0) };
    let mut shown = vec![(None, None); cards.len()];
    let mut fans = None;
    for turn in 0u32.. {
        fans = std::fs::read(settings)
            .ok()
            .and_then(|s| wanted(&s))
            .or(fans);
        let Some(fans) = fans.as_ref().filter(|f| f.on) else {
            return 0;
        };
        for (card, (held, sent)) in cards.iter().zip(&mut shown) {
            // Without a temperature only the card itself knows what's safe.
            let Some(heat) = card.heat() else { return 3 };
            *held = Some(settled(*held, heat));
            let new = speed(fans, held.unwrap_or(heat), card.lowest().unwrap_or(30));
            // Now and then again, as the driver forgets it when the PC sleeps.
            if *sent != Some(new) || turn % 10 == 0 {
                if !card.set(new) {
                    return 4;
                }
                *sent = Some(new);
            }
        }
        if unsafe { WaitForSingleObject(app, 1000) } != WAIT_TIMEOUT {
            return 0;
        }
    }
    0
}

/// The running helper's process, as a number because a static can't hold a pointer.
static HELPER: Mutex<usize> = Mutex::new(0);
fn alive(helper: usize) -> bool {
    helper != 0 && unsafe { WaitForSingleObject(helper as HANDLE, 0) } == WAIT_TIMEOUT
}
/// Whether the app controls the fans now. Not while Windows still asks.
pub fn running() -> bool {
    HELPER.try_lock().is_ok_and(|h| alive(*h))
}
/// Starts the helper. Windows asks the user first.
pub fn start(settings: &Path) -> Result<(), String> {
    let mut helper = HELPER.lock().unwrap_or_else(|e| e.into_inner());
    if alive(*helper) {
        return Ok(());
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (verb, exe) = (wide("runas"), wide(&exe.to_string_lossy()));
    let args = format!("--fans {} \"{}\"", std::process::id(), settings.display());
    let args = wide(&args);
    let process = unsafe {
        let mut info: SHELLEXECUTEINFOW = mem::zeroed();
        info.cbSize = mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        // Otherwise the question can hide behind the taskbar.
        info.hwnd = GetForegroundWindow();
        info.lpVerb = verb.as_ptr();
        info.lpFile = exe.as_ptr();
        info.lpParameters = args.as_ptr();
        if ShellExecuteExW(&mut info) == 0 {
            return Err(match GetLastError() {
                ERROR_CANCELLED => {
                    "Windows needs your OK to change fan speeds. Nothing changed.".into()
                }
                error => format!("Couldn't start fan control: Windows error {error}"),
            });
        }
        info.hProcess
    };
    // It ends at once if the card refuses.
    let mut code = 0;
    unsafe {
        if WaitForSingleObject(process, 1500) != WAIT_TIMEOUT {
            GetExitCodeProcess(process, &mut code);
            CloseHandle(process);
            return Err(format!(
                "The graphics card doesn't let the app set its fans ({code})."
            ));
        }
        if *helper != 0 {
            CloseHandle(*helper as HANDLE);
        }
    }
    *helper = process as usize;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speeds_stay_safe() {
        let mut f = Fans::default();
        // On the curve, between two points, and past its ends.
        assert_eq!([20, 40, 55, 60].map(|t| speed(&f, t, 30)), [30, 30, 40, 45]);
        assert_eq!(speed(&f, 95, 30), 100);
        // A card has a lowest speed, and it can be 0.
        f.curve = vec![0; FAN_HEAT.len()];
        assert_eq!([speed(&f, 40, 30), speed(&f, 40, 0)], [30, 0]);
        // A hot card is cooled whatever the settings say.
        assert_eq!(
            [70, 71, 78, 85, 90].map(|t| speed(&f, t, 30)),
            [30, 44, 72, 100, 100]
        );
        f.by_heat = false;
        f.speed = 60;
        assert_eq!([30, 65, 85].map(|t| speed(&f, t, 30)), [60, 60, 100]);
    }
    #[test]
    fn small_drops_change_nothing() {
        assert_eq!(settled(None, 50), 50);
        assert_eq!(settled(Some(50), 53), 53);
        assert_eq!(settled(Some(53), 50), 53);
        assert_eq!(settled(Some(53), 49), 52);
    }
    #[test]
    fn only_the_fans_are_read_from_the_settings() {
        let fans = wanted(br#"{"low":20,"fans":{"on":true,"by_heat":false,"speed":70}}"#).unwrap();
        assert!(fans.on && !fans.by_heat && fans.speed == 70 && fans.curve.len() == 5);
        // Settings from before this existed, a wrong curve, and half a file.
        assert_eq!(wanted(b"{}"), Some(Fans::default()));
        let odd = wanted(br#"{"fans":{"on":true,"curve":[10,200]}}"#).unwrap();
        assert_eq!(odd.curve, Fans::default().curve);
        assert_eq!(wanted(b"{\"fans\":{"), None);
    }
    /// Prints the fans of this PC's cards. Changes nothing.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("{:#?}", read());
    }
}
