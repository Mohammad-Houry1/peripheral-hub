#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(windows)]
mod boards;
mod devices;
mod gpu;
mod hardware;
mod model;
mod peripherals;
mod protocol;
#[cfg(windows)]
mod report;
mod shortcuts;
#[cfg(windows)]
mod studio;
#[cfg(windows)]
fn main() {
    studio::run().expect("Peripheral Hub could not start");
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Hardware integration requires Windows. Run npm run dev for the browser preview.");
}
