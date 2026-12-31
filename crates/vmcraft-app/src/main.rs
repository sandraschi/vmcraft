#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui;

mod app;
mod chat_ui;
mod drain;
mod help_ui;
mod iso_ui;
mod modals;
mod pages_infra;
mod pages_ops;
mod pages_vms;
mod parsers;
mod settings_ui;
mod theme;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke") {
        println!("vmcraft-app smoke ok");
        return Ok(());
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("vmcraft - VM workstation")
        .with_inner_size([1180.0, 680.0])
        .with_min_inner_size([720.0, 480.0]);
    let opts = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "vmcraft - VM workstation",
        opts,
        Box::new(|cc| Ok(Box::new(app::VmApp::new(cc)))),
    )
}
