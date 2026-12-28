#![windows_subsystem = "windows"]

#[cfg(windows)]
mod net;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    window::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("restat is a Windows app. Elsewhere, try: cargo run --example capturas, or --example consulta.");
}
