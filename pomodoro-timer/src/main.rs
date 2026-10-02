use std::{path::Path, process::ExitCode};

use pomodoro_timer::{config, timer::Timer, tui};

fn main() -> ExitCode {
    // validare prima di aprire la TUI mantiene leggibili gli errori di avvio.
    let config = match config::load(Path::new("focus.toml")) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let mut timer = Timer::new(config);
    match tui::run(&mut timer) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Ratatui ha gia' tentato il ripristino prima della diagnostica.
            eprintln!("Errore del terminale: {error}");
            ExitCode::FAILURE
        }
    }
}
