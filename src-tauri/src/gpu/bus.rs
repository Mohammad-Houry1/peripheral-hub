//! The I2C bus that a graphics card's light is on, through the driver's own library: NVAPI for
//! NVIDIA, ADL for AMD. Needs no administrator rights. The light is on port 1 with both.
use std::{
    ffi::{c_char, c_void},
    mem, ptr,
    sync::OnceLock,
};
use windows_sys::Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

/// NV_I2C_INFO, version 3.
#[repr(C)]
pub struct NvI2c {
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
type NvTransfer = unsafe extern "C" fn(Handle, *mut NvI2c, *mut u32) -> i32;

/// ADLI2C.
#[repr(C)]
pub struct AmdI2c {
    size: i32,
    line: i32,
    address: i32,
    offset: i32,
    /// 1 reads, 2 writes.
    action: i32,
    speed: i32,
    len: i32,
    data: *mut u8,
}
type AmdTransfer = unsafe extern "C" fn(Handle, i32, *mut AmdI2c) -> i32;
/// AdapterInfo.
#[repr(C)]
struct Adapter {
    size: i32,
    index: i32,
    udid: [u8; 256],
    bus: i32,
    device: i32,
    function: i32,
    vendor: i32,
    names: [[u8; 256]; 2],
    present: i32,
    exist: i32,
    drivers: [[u8; 256]; 2],
    pnp: [u8; 256],
    display: i32,
}

/// One card's bus.
#[derive(Clone, Copy)]
pub enum Bus {
    Nvidia {
        card: Handle,
        write: NvTransfer,
        read: NvTransfer,
    },
    Amd {
        driver: Handle,
        card: i32,
        transfer: AmdTransfer,
    },
}

pub unsafe fn library(name: &str) -> Option<HMODULE> {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let dll = LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    (!dll.is_null()).then_some(dll)
}

/// Every card's bus, with its PCI and subsystem IDs: the device in the high half, the vendor in the
/// low one.
pub fn cards() -> Vec<(Bus, u32, u32)> {
    let mut list = unsafe { nvidia() }.unwrap_or_default();
    list.extend(unsafe { amd() }.unwrap_or_default());
    list
}
unsafe fn nvidia() -> Option<Vec<(Bus, u32, u32)>> {
    let dll = library("nvapi64.dll")?;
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
    let write: NvTransfer = mem::transmute(get(0x283A_C65A)?);
    let read: NvTransfer = mem::transmute(get(0x4D7B_0709)?);
    let (mut cards, mut count) = ([ptr::null_mut(); 64], 0);
    if init() != 0 || list(cards.as_mut_ptr(), &mut count) != 0 {
        return None;
    }
    let mut found = vec![];
    for card in cards.into_iter().take(count as usize) {
        let (mut device, mut sub, mut rev, mut ext) = (0, 0, 0, 0);
        if ids(card, &mut device, &mut sub, &mut rev, &mut ext) == 0 {
            found.push((Bus::Nvidia { card, write, read }, device, sub));
        }
    }
    Some(found)
}
/// AMD's library, its handle and the cards.
unsafe fn adapters() -> Option<(HMODULE, Handle, Vec<Adapter>)> {
    type Create = unsafe extern "C" fn(
        unsafe extern "system" fn(i32) -> *mut c_void,
        i32,
        *mut Handle,
    ) -> i32;
    extern "C" {
        fn malloc(len: usize) -> *mut c_void;
    }
    unsafe extern "system" fn memory(len: i32) -> *mut c_void {
        malloc(len.max(0) as usize)
    }
    let dll = library("atiadlxx.dll")?;
    let get = |name: *const c_char| GetProcAddress(dll, name.cast());
    let create: Create = mem::transmute(get(c"ADL2_Main_Control_Create".as_ptr())?);
    let count: unsafe extern "C" fn(Handle, *mut i32) -> i32 =
        mem::transmute(get(c"ADL2_Adapter_NumberOfAdapters_Get".as_ptr())?);
    let info: unsafe extern "C" fn(Handle, *mut Adapter, i32) -> i32 =
        mem::transmute(get(c"ADL2_Adapter_AdapterInfo_Get".as_ptr())?);
    // Kept, because making one is slow. The number is a pointer, which a static can't hold.
    static DRIVER: OnceLock<usize> = OnceLock::new();
    let driver = *DRIVER.get_or_init(|| {
        let mut driver = ptr::null_mut();
        let made = create(memory, 1, &mut driver) >= 0;
        if made {
            driver as usize
        } else {
            0
        }
    }) as Handle;
    let mut n = 0;
    if driver.is_null() || count(driver, &mut n) < 0 || !(1..=256).contains(&n) {
        return None;
    }
    let mut adapters: Vec<Adapter> = (0..n).map(|_| mem::zeroed()).collect();
    let len = mem::size_of_val(&adapters[..]) as i32;
    if info(driver, adapters.as_mut_ptr(), len) < 0 {
        return None;
    }
    // A card is listed once for each display it can have.
    let mut seen = vec![];
    adapters.retain(|a| {
        let place = (a.bus, a.device);
        let new = !seen.contains(&place);
        seen.push(place);
        new
    });
    Some((dll, driver, adapters))
}
unsafe fn amd() -> Option<Vec<(Bus, u32, u32)>> {
    let (dll, driver, adapters) = adapters()?;
    let transfer = GetProcAddress(dll, c"ADL2_Display_WriteAndReadI2C".as_ptr().cast())?;
    let transfer: AmdTransfer = mem::transmute(transfer);
    let bus = |a: &Adapter| {
        let (pci, sub) = pnp_ids(&a.pnp)?;
        let card = a.index;
        let bus = Bus::Amd {
            driver,
            card,
            transfer,
        };
        Some((bus, pci, sub))
    };
    Some(adapters.iter().filter_map(bus).collect())
}
/// ADLPMLogDataOutput: whether the card has each sensor, and its value.
#[repr(C)]
struct Sensors {
    size: i32,
    list: [[i32; 2]; 256],
}
impl Sensors {
    fn value(&self, sensor: usize) -> Option<u32> {
        let [supported, value] = self.list[sensor];
        (supported != 0).then_some(value.max(0) as u32)
    }
}
/// The name of every AMD card with its temperature, fan speed per minute and in percent.
pub fn amd_sensors() -> Vec<(String, [Option<u32>; 3])> {
    let ask = || unsafe {
        let (dll, driver, adapters) = adapters()?;
        let query = GetProcAddress(dll, c"ADL2_New_QueryPMLogData_Get".as_ptr().cast())?;
        let query: unsafe extern "C" fn(Handle, i32, *mut Sensors) -> i32 = mem::transmute(query);
        let read = |a: &Adapter| {
            let mut s: Sensors = mem::zeroed();
            s.size = mem::size_of::<Sensors>() as i32;
            let end = a.names[0].iter().position(|c| *c == 0).unwrap_or(256);
            let name = String::from_utf8_lossy(&a.names[0][..end])
                .trim()
                .to_string();
            (query(driver, a.index, &mut s) >= 0).then(|| (name, [8, 14, 15].map(|i| s.value(i))))
        };
        Some(adapters.iter().filter_map(read).collect())
    };
    ask().unwrap_or_default()
}
/// The IDs in "PCI\VEN_1002&DEV_73BF&SUBSYS_E4381DA2&REV_C1".
pub fn pnp_ids(pnp: &[u8]) -> Option<(u32, u32)> {
    let text = String::from_utf8_lossy(pnp);
    let after = |key: &str, len: usize| {
        let at = text.find(key)? + key.len();
        u32::from_str_radix(text.get(at..at + len)?, 16).ok()
    };
    Some((
        after("DEV_", 4)? << 16 | after("VEN_", 4)?,
        after("SUBSYS_", 8)?,
    ))
}

impl Bus {
    pub fn write(&self, address: u8, register: Option<u8>, data: &[u8]) -> Option<()> {
        match *self {
            Bus::Nvidia { card, write, .. } => {
                nv(card, write, address, register, &mut data.to_vec())
            }
            Bus::Amd {
                driver,
                card,
                transfer,
            } => {
                let mut data: Vec<u8> = register.into_iter().chain(data.iter().copied()).collect();
                adl(driver, card, transfer, address, 0, 2, &mut data)
            }
        }
    }
    pub fn read(&self, address: u8, register: Option<u8>, data: &mut [u8]) -> Option<()> {
        match *self {
            Bus::Nvidia { card, read, .. } => nv(card, read, address, register, data),
            Bus::Amd {
                driver,
                card,
                transfer,
            } => {
                let offset = register.unwrap_or_default();
                adl(driver, card, transfer, address, offset, 1, data)
            }
        }
    }
}
fn nv(
    card: Handle,
    transfer: NvTransfer,
    address: u8,
    register: Option<u8>,
    data: &mut [u8],
) -> Option<()> {
    let (mut at, mut unknown) = (register.unwrap_or_default(), 0u32);
    let mut info = NvI2c {
        version: mem::size_of::<NvI2c>() as u32 | 3 << 16,
        display_mask: 0,
        is_ddc_port: 0,
        address: address << 1,
        register: &mut at,
        register_len: register.is_some() as u32,
        data: data.as_mut_ptr(),
        len: data.len() as u32,
        speed: 0xFFFF,
        speed_khz: 0,
        port: 1,
        port_set: 1,
    };
    let result = unsafe { transfer(card, &mut info, &mut unknown) };
    (result == 0).then_some(())
}
fn adl(
    driver: Handle,
    card: i32,
    transfer: AmdTransfer,
    address: u8,
    offset: u8,
    action: i32,
    data: &mut [u8],
) -> Option<()> {
    let mut info = AmdI2c {
        size: mem::size_of::<AmdI2c>() as i32,
        line: 1,
        address: (address as i32) << 1,
        offset: offset as i32,
        action,
        speed: 100,
        len: data.len() as i32,
        data: data.as_mut_ptr(),
    };
    // Positive numbers are warnings.
    (unsafe { transfer(driver, card, &mut info) } >= 0).then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_layouts() {
        assert_eq!(mem::size_of::<NvI2c>(), 64);
        assert_eq!(mem::offset_of!(NvI2c, register), 16);
        assert_eq!(mem::offset_of!(NvI2c, data), 32);
        assert_eq!(mem::offset_of!(NvI2c, port), 52);
        assert_eq!(mem::size_of::<AmdI2c>(), 40);
        assert_eq!(mem::offset_of!(AmdI2c, data), 32);
        // 9 numbers and 6 texts.
        assert_eq!(mem::size_of::<Adapter>(), 9 * 4 + 6 * 256);
        assert_eq!(mem::offset_of!(Adapter, pnp), 8 * 4 + 5 * 256);
        assert_eq!(mem::size_of::<Sensors>(), 4 + 256 * 8);
    }
    #[test]
    fn ids_of_an_amd_card() {
        let text = br"PCI\VEN_1002&DEV_73BF&SUBSYS_E4381DA2&REV_C1";
        assert_eq!(pnp_ids(text), Some((0x73BF_1002, 0xE438_1DA2)));
        assert_eq!(pnp_ids(b"PCI"), None);
    }
}
