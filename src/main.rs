#![windows_subsystem = "windows"]

#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    window::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("restat es para Windows. En otros sistemas: cargo run --example capturas, o --example consulta.");
}
