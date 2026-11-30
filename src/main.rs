#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Шорашим (Shorashim) — native desktop app (iced). The app itself lives
//! in the library (`src/gui.rs`); this binary adds the desktop command line.

fn main() -> iced::Result {
    // `shorashim ctl …`, `shorashim mcp`, `shorashim --headless …`.
    if let Some(code) = shorashim::automation::cli::main_hook() {
        std::process::exit(code);
    }
    // «Приложения и возможности» runs `shorashim.exe --uninstall`.
    let args: Vec<String> = std::env::args().collect();
    if shorashim::install::handle_cli(&args) {
        return Ok(());
    }
    shorashim::install::cleanup_after_update();
    shorashim::gui::run()
}
