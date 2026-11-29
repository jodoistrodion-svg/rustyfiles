#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! DirectLook: Hızlı Bakış, rustyfiles'tan ayrı süreç.

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    unsafe { std::env::set_var("MIMALLOC_PURGE_DELAY", "0"); }
    rf_app::look::app::main();
}
