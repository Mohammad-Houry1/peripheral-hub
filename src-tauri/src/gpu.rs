//! The light on Gigabyte graphics cards, reached over the card's I2C bus through NVAPI. Only cards in
//! hardware.json are touched. Commands come from OpenRGB. Never send 0xAA: it saves to the card.
use crate::hardware::{Card, HARDWARE};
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
        Self::find().map(|light| light.model)
    }
    /// Finds a listed card and checks that its lighting chip answers. Changes no color.
    pub fn open() -> Option<Self> {
        let light = Self::find()?;
        light.send([0xAB, 0, 0, 0])?;
        let id = [
            light.receive()?,
            light.receive()?,
            light.receive()?,
            light.receive()?,
        ];
        (id[0] == 0xAB && matches!(id[1], 0x10 | 0x11 | 0x12 | 0x14)).then_some(light)
    }
    fn find() -> Option<Self> {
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
            let (card, model) = cards.into_iter().take(count as usize).find_map(|card| {
                let (mut device, mut sub, mut rev, mut ext) = (0, 0, 0, 0);
                if ids(card, &mut device, &mut sub, &mut rev, &mut ext) != 0 {
                    return None;
                }
                let mut list = HARDWARE.gpu.iter();
                list.find(|c| (c.pci.pci(), c.subsystem.pci()) == (device, sub))
                    .map(|model| (card, model))
            })?;
            Some(Self {
                card,
                model,
                write,
                read,
                shown: None,
            })
        }
    }
    /// Moves one byte with no register address, on port 1, where the lighting chip sits.
    fn byte(&self, transfer: Transfer, mut value: u8) -> Option<u8> {
        let (mut register, mut unknown) = (0u8, 0u32);
        let mut info = I2c {
            version: mem::size_of::<I2c>() as u32 | 3 << 16,
            display_mask: 0,
            is_ddc_port: 0,
            address: self.model.address << 1,
            register: &mut register,
            register_len: 0,
            data: &mut value,
            len: 1,
            speed: 0xFFFF,
            speed_khz: 0,
            port: 1,
            port_set: 1,
        };
        let result = unsafe { transfer(self.card, &mut info, &mut unknown) };
        (result == 0).then_some(value)
    }
    fn receive(&self) -> Option<u8> {
        self.byte(self.read, 0)
    }
    fn send(&self, command: [u8; 4]) -> Option<()> {
        for b in command {
            self.byte(self.write, b)?;
        }
        Some(())
    }
    /// Shows a color. Changes go out at most 10 times a second to keep the card's bus quiet, and
    /// an unchanged color every 5 seconds in case another app replaced it.
    pub fn show(&mut self, color: [u8; 3]) -> bool {
        // No recent color means first use, or the PC slept and the chip may have reset.
        let last = self
            .shown
            .map(|(old, at)| (old, at.elapsed()))
            .filter(|(_, age)| *age < Duration::from_secs(20));
        if last.is_some_and(|(old, age)| {
            age < Duration::from_millis(90) || old == color && age < Duration::from_secs(5)
        }) {
            return true;
        }
        // Static mode at full brightness; the app dims and animates colors itself.
        if last.is_none() && self.send([0x88, 1, 0, 0x63]).is_none() {
            return false;
        }
        self.shown = Some((color, Instant::now()));
        let [r, g, b] = color;
        self.send([0x40, r, g, b]).is_some()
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
    /// Asks the real card's lighting chip who it is; changes no color.
    #[test]
    #[ignore]
    fn card_answers() {
        assert!(Light::open().is_some());
    }
}
