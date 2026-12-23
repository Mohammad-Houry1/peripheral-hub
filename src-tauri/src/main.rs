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
    // The helper with administrator rights; see gpu/fans.rs.
    let args: Vec<_> = std::env::args_os().collect();
    if let [_, mode, app, settings] = &args[..] {
        if mode == "--fans" {
            let app = app.to_str().and_then(|a| a.parse().ok()).unwrap_or(0);
            std::process::exit(gpu::fans::helper(app, settings.as_ref()));
        }
    }
    studio::run().expect("Peripheral Hub could not start");
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Hardware integration requires Windows. Run npm run dev for the browser preview.");
}
