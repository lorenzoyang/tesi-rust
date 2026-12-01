//! Vista della TUI: traduce il modello in celle senza leggere il tempo né cambiare stato.

use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

use crate::timer::{Phase, Timer, TimerState};

/// Dimensioni minime per mostrare timer, contesto e tutti i comandi.
pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 12;

/// Formatta il residuo in minuti e secondi, arrotondando per eccesso.
///
/// Un residuo positivo inferiore a un secondo deve ancora apparire come `00:01`:
/// soltanto il modello decide quando il timer ha davvero raggiunto lo zero.
pub fn format_remaining(remaining: Duration) -> String {
    let seconds = remaining
        .as_secs()
        .saturating_add(u64::from(remaining.subsec_nanos() != 0));
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

// TODO (da rimuovere): la mia `view` dipende da un `Frame`, mentre il metodo `render`
// di un `Widget` riceve direttamente un `Rect` e un `&mut Buffer`.
// una vista che implementa `Widget` si può quindi disegnare nei test direttamente in un
// `Buffer`, senza passare da un `Frame`. Nel mio caso, invece, il `Frame` si ottiene da un
// `Terminal` (per esempio con `Terminal::draw`), che nei test richiede un backend
// come `TestBackend`.
/// Disegna esclusivamente a partire da una lettura condivisa del modello.
pub fn view(timer: &Timer, frame: &mut Frame) {
    let area = frame.area();

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_small_terminal(frame, area);
        return;
    }

    let panel = area.centered(Constraint::Length(72), Constraint::Length(14));

    let block = Block::bordered()
        .title(" Pomodoro Focus Timer ")
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Color::DarkGray);

    // lo spazio interno al bordo del block
    let inner = block.inner(panel);

    // disegna il block dentro il panel
    frame.render_widget(block, panel);

    let accent = match timer.phase() {
        Phase::Focus => Color::Cyan,
        Phase::Break => Color::Green,
    };
    let (context, next) = context_lines(timer);
    let action = match timer.state() {
        TimerState::Ready => "avvia",
        TimerState::Running { .. } => "sospendi",
        TimerState::Paused { .. } => "riprendi",
        TimerState::Completed => "avvia fase successiva",
    };

    // dieci righe entrano esattamente nell'area utile di un terminale 60 × 12.
    // il colore è un aiuto visivo: fase e stato restano sempre scritti per esteso.
    let lines = vec![
        Line::from(format!("Fase: {}", timer.phase().label()))
            .fg(accent)
            .bold(),
        Line::from(format!("Stato: {}", timer.state().label())),
        Line::from(""),
        Line::from(format_remaining(timer.remaining()))
            .fg(accent)
            .bold(),
        Line::from(""),
        Line::from(context),
        Line::from(next),
        Line::from(""),
        Line::from(format!("Spazio: {action} | r: azzera")),
        Line::from("q / Ctrl+C: esci"),
    ];

    // disegna il paragrafo centrato orizzontalmente
    // in un'area alta 10 righe, centrata verticalmente dentro `inner`
    frame.render_widget(
        Paragraph::new(lines).centered(),
        inner.centered_vertically(Constraint::Length(10)),
    );
}

fn context_lines(timer: &Timer) -> (String, String) {
    let context = match timer.state() {
        TimerState::Ready => "Il timer attende il tuo avvio.".to_owned(),
        TimerState::Running { .. } => "Il timer è in esecuzione.".to_owned(),
        TimerState::Paused { .. } => "Il tempo rimane fermo fino alla ripresa.".to_owned(),
        TimerState::Completed => format!("{} completata.", timer.phase().label()),
    };
    let next = if matches!(timer.state(), TimerState::Completed) {
        format!("Prossima fase: {}.", timer.phase().opposite().label())
    } else {
        String::new()
    };
    (context, next)
}

fn render_small_terminal(frame: &mut Frame, area: Rect) {
    if area.is_empty() {
        return;
    }

    // anche una sola cella riceve un indicatore leggibile, senza bordi o padding.
    let warning = match area.width {
        0..=5 => "!",
        6..=18 => "60x12!",
        19..=25 => "Servono 60x12 celle",
        _ => "Terminale troppo piccolo",
    };

    let mut lines = vec![Line::from(warning).yellow()];
    if area.width >= 26 && area.height >= 2 {
        lines.push(Line::from("Dimensione minima: 60x12"));
    }
    if area.width >= 26 && area.height >= 3 {
        lines.push(Line::from("q / Ctrl+C: esci"));
    }

    frame.render_widget(Paragraph::new(lines).centered(), area);
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

    use super::*;
    use crate::{
        config::Config,
        update::{Message, update},
    };

    fn render(timer: &Timer, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| view(timer, frame)).unwrap();
        terminal.backend().buffer().clone()
    }

    fn content(buffer: &Buffer) -> String {
        let area = buffer.area;
        (area.top()..area.bottom())
            .map(|y| {
                (area.left()..area.right())
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn remaining_time_rounds_up_without_losing_large_minute_values() {
        for (remaining, expected) in [
            (Duration::ZERO, "00:00"),
            (Duration::from_nanos(1), "00:01"),
            (Duration::from_millis(1_001), "00:02"),
            (Duration::from_secs(59), "00:59"),
            (Duration::from_secs(59) + Duration::from_nanos(1), "01:00"),
            (Duration::from_secs(60), "01:00"),
            (Duration::from_secs(10_800), "180:00"),
        ] {
            assert_eq!(format_remaining(remaining), expected);
        }
    }

    #[test]
    fn initial_view_shows_timer_and_commands_at_minimum_size() {
        let screen = content(&render(&Timer::default(), MIN_WIDTH, MIN_HEIGHT));
        for expected in [
            "Pomodoro Focus Timer",
            "Fase: Concentrazione",
            "Stato: Pronto",
            "25:00",
            "Spazio: avvia | r: azzera",
            "q / Ctrl+C: esci",
        ] {
            assert!(screen.contains(expected), "Manca: {expected}\n{screen}");
        }
    }

    #[test]
    fn running_and_paused_views_show_the_available_action() {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let start = Instant::now();

        update(&mut timer, Message::Toggle, start);
        let screen = content(&render(&timer, MIN_WIDTH, MIN_HEIGHT));
        assert!(screen.contains("Stato: In esecuzione"), "{screen}");
        assert!(screen.contains("Spazio: sospendi"), "{screen}");

        update(&mut timer, Message::Toggle, start + Duration::from_secs(10));
        let screen = content(&render(&timer, MIN_WIDTH, MIN_HEIGHT));
        for expected in ["Stato: Sospeso", "00:50", "Spazio: riprendi"] {
            assert!(screen.contains(expected), "Manca: {expected}\n{screen}");
        }
    }

    #[test]
    fn completed_view_announces_the_break_and_then_shows_it() {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let start = Instant::now();
        let completed_at = start + Duration::from_secs(60);

        update(&mut timer, Message::Toggle, start);
        update(&mut timer, Message::Tick, completed_at);
        let screen = content(&render(&timer, MIN_WIDTH, MIN_HEIGHT));
        for expected in [
            "Stato: Completato",
            "00:00",
            "Concentrazione completata.",
            "Prossima fase: Pausa.",
            "Spazio: avvia fase successiva",
        ] {
            assert!(screen.contains(expected), "Manca: {expected}\n{screen}");
        }

        update(&mut timer, Message::Toggle, completed_at);
        let screen = content(&render(&timer, MIN_WIDTH, MIN_HEIGHT));
        assert!(screen.contains("Fase: Pausa"), "{screen}");
        assert!(screen.contains("Stato: In esecuzione"), "{screen}");
    }

    #[test]
    fn small_terminal_shows_a_warning_that_fits() {
        for (width, height, expected) in [
            (1, 1, "!"),
            (5, 1, "!"),
            (6, 1, "60x12!"),
            (18, 1, "60x12!"),
            (19, 1, "Servono 60x12 celle"),
            (25, 1, "Servono 60x12 celle"),
            (26, 1, "Terminale troppo piccolo"),
            (59, 12, "Terminale troppo piccolo"),
            (60, 11, "Terminale troppo piccolo"),
        ] {
            let screen = content(&render(&Timer::default(), width, height));
            assert_eq!(
                screen.lines().next().unwrap().trim(),
                expected,
                "dimensioni {width}x{height}"
            );
        }
    }

    #[test]
    fn one_cell_warning_is_yellow() {
        let actual = render(&Timer::default(), 1, 1);
        let expected = Buffer::with_lines([Line::from("!").yellow()]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn empty_areas_can_be_rendered() {
        let model = Timer::default();
        for (width, height) in [(0, 0), (0, 12), (60, 0)] {
            assert!(render(&model, width, height).content.is_empty());
        }
    }
}
