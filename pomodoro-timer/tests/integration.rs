//! Scenari tra moduli pubblici, con file reali e rendering in memoria.

use std::{
    fs,
    time::{Duration, Instant},
};

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use pomodoro_timer::{
    config::{self, Config, ConfigError, LoadError},
    input::message_from_event,
    timer::{Phase, Timer, TimerState},
    ui::view,
    update::{Message, update},
};
use ratatui::{Terminal, backend::TestBackend};

fn press(timer: &mut Timer, character: char, now: Instant) {
    let event = Event::Key(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE));
    let message = message_from_event(event).expect("il tasto deve essere riconosciuto");
    update(timer, message, now);
}

fn assert_screen(terminal: &mut Terminal<TestBackend>, timer: &Timer, expected: &[&str]) {
    terminal.draw(|frame| view(timer, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    let screen = (area.top()..area.bottom())
        .map(|y| {
            (area.left()..area.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    for text in expected {
        assert!(screen.contains(text), "Manca: {text}\n{screen}");
    }
}

#[test]
fn custom_config_drives_a_complete_cycle_through_input_and_view() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("focus.toml");
    fs::write(&path, "focus_minutes = 1\nbreak_minutes = 2\n").unwrap();
    let mut timer = Timer::new(config::load(&path).unwrap());
    let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
    // gli offset simulano il tempo trascorso, senza attese reali.
    let start = Instant::now();

    assert_eq!(timer.phase(), Phase::Focus);
    assert_eq!(timer.state(), TimerState::Ready);
    assert_eq!(timer.remaining(), Duration::from_secs(60));
    assert_screen(
        &mut terminal,
        &timer,
        &["Fase: Concentrazione", "Stato: Pronto", "01:00"],
    );

    press(&mut timer, ' ', start);
    assert!(matches!(timer.state(), TimerState::Running { .. }));
    assert_screen(
        &mut terminal,
        &timer,
        &["Stato: In esecuzione", "01:00", "Spazio: sospendi"],
    );

    update(&mut timer, Message::Tick, start + Duration::from_secs(60));
    assert_eq!(timer.state(), TimerState::Completed);
    // dopo la scadenza, la fase successiva attende un nuovo Spazio.
    update(&mut timer, Message::Tick, start + Duration::from_secs(90));
    assert_eq!(timer.phase(), Phase::Focus);
    assert_eq!(timer.state(), TimerState::Completed);
    assert_eq!(timer.remaining(), Duration::ZERO);
    assert_screen(
        &mut terminal,
        &timer,
        &[
            "Stato: Completato",
            "00:00",
            "Concentrazione completata.",
            "Prossima fase: Pausa.",
            "Spazio: avvia fase successiva",
        ],
    );

    press(&mut timer, ' ', start + Duration::from_secs(90));
    assert_eq!(timer.phase(), Phase::Break);
    assert!(matches!(timer.state(), TimerState::Running { .. }));
    assert_eq!(timer.remaining(), Duration::from_secs(120));
    assert_screen(
        &mut terminal,
        &timer,
        &["Fase: Pausa", "Stato: In esecuzione", "02:00"],
    );

    update(&mut timer, Message::Tick, start + Duration::from_secs(210));
    assert_eq!(timer.state(), TimerState::Completed);
    update(&mut timer, Message::Tick, start + Duration::from_secs(240));
    assert_eq!(timer.phase(), Phase::Break);
    assert_eq!(timer.state(), TimerState::Completed);
    assert_eq!(timer.remaining(), Duration::ZERO);
    assert_screen(
        &mut terminal,
        &timer,
        &[
            "Stato: Completato",
            "00:00",
            "Pausa completata.",
            "Prossima fase: Concentrazione.",
        ],
    );

    press(&mut timer, ' ', start + Duration::from_secs(240));
    assert_eq!(timer.phase(), Phase::Focus);
    assert!(matches!(timer.state(), TimerState::Running { .. }));
    assert_eq!(timer.remaining(), Duration::from_secs(60));
    assert_screen(
        &mut terminal,
        &timer,
        &["Fase: Concentrazione", "Stato: In esecuzione", "01:00"],
    );

    assert!(!timer.should_quit());
    press(&mut timer, 'q', start + Duration::from_secs(240));
    assert!(timer.should_quit());
}

#[test]
fn keyboard_pause_resume_and_reset_preserve_the_break_phase() {
    let mut timer = Timer::new(Config::new(1, 2).unwrap());
    let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
    let start = Instant::now();

    press(&mut timer, ' ', start);
    update(&mut timer, Message::Tick, start + Duration::from_secs(60));
    press(&mut timer, ' ', start + Duration::from_secs(60));
    assert_eq!(timer.phase(), Phase::Break);

    press(&mut timer, ' ', start + Duration::from_secs(90));
    assert_eq!(
        timer.state(),
        TimerState::Paused {
            remaining: Duration::from_secs(90),
        }
    );
    assert_screen(
        &mut terminal,
        &timer,
        &["Fase: Pausa", "Stato: Sospeso", "01:30", "Spazio: riprendi"],
    );

    // Cinque minuti in sospensione non consumano il residuo.
    update(&mut timer, Message::Tick, start + Duration::from_secs(390));
    assert_eq!(
        timer.state(),
        TimerState::Paused {
            remaining: Duration::from_secs(90),
        }
    );

    press(&mut timer, ' ', start + Duration::from_secs(390));
    update(&mut timer, Message::Tick, start + Duration::from_secs(400));
    assert!(matches!(timer.state(), TimerState::Running { .. }));
    assert_eq!(timer.remaining(), Duration::from_secs(80));
    assert_screen(
        &mut terminal,
        &timer,
        &["Stato: In esecuzione", "01:20", "Spazio: sospendi"],
    );

    press(&mut timer, 'r', start + Duration::from_secs(400));
    assert_eq!(timer.phase(), Phase::Break);
    assert_eq!(timer.state(), TimerState::Ready);
    assert_eq!(timer.remaining(), Duration::from_secs(120));
    assert_screen(
        &mut terminal,
        &timer,
        &["Fase: Pausa", "Stato: Pronto", "02:00", "Spazio: avvia"],
    );
}

#[test]
fn missing_config_uses_default_durations_and_initial_view() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("focus.toml");
    let config = config::load(&path).unwrap();

    assert_eq!(config.focus_duration(), Duration::from_secs(25 * 60));
    assert_eq!(config.break_duration(), Duration::from_secs(5 * 60));

    let timer = Timer::new(config);
    assert_eq!(timer.phase(), Phase::Focus);
    assert_eq!(timer.state(), TimerState::Ready);
    assert_eq!(timer.remaining(), Duration::from_secs(25 * 60));
    let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
    assert_screen(
        &mut terminal,
        &timer,
        &[
            "Fase: Concentrazione",
            "Stato: Pronto",
            "25:00",
            "Spazio: avvia",
        ],
    );
}

#[test]
fn invalid_config_reports_its_path_and_validation_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("focus.toml");
    fs::write(&path, "focus_minutes = 0\nbreak_minutes = 5\n").unwrap();

    let error = config::load(&path).unwrap_err();
    assert!(
        matches!(
            &error,
            LoadError::Invalid {
                path: error_path,
                source: ConfigError::OutOfRange { field: "focus_minutes", value: 0 },
            } if error_path == &path
        ),
        "Errore inatteso: {error:?}"
    );
}

#[test]
fn directory_instead_of_config_reports_a_read_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("focus.toml");
    // Una directory provoca un errore di lettura senza alterare i permessi.
    fs::create_dir(&path).unwrap();

    let error = config::load(&path).unwrap_err();
    assert!(
        matches!(&error, LoadError::Read { path: error_path, .. } if error_path == &path),
        "Errore inatteso: {error:?}"
    );
}
