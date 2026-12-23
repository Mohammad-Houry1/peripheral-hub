#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
#[cfg(windows)]
mod boards;
mod devices;
mod gear;
mod gpu;
mod hardware;
mod headset_frames;
#[cfg(windows)]
mod helper;
mod model;
mod peripherals;
mod protocol;
#[cfg(windows)]
mod ram;
#[cfg(windows)]
mod report;
mod shortcuts;
#[cfg(windows)]
mod studio;
mod tuning;
#[cfg(windows)]
fn main() {
    // A helper with administrator rights; see helper.rs.
    let args: Vec<_> = std::env::args_os().collect();
    if let [_, mode, app, settings] = &args[..] {
        let app = app.to_str().and_then(|a| a.parse().ok()).unwrap_or(0);
        if mode == "--fans" {
            std::process::exit(gpu::fans::helper(app, settings.as_ref()));
        }
        if mode == "--ram" {
            std::process::exit(ram::helper(app, settings.as_ref()));
        }
    }
    studio::run().expect("Peripheral Hub could not start");
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Hardware integration requires Windows. Run npm run dev for the browser preview.");
}
