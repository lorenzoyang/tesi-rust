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
        6..=17 => "60x12!",
        18..=25 => "Servono 60x12 celle",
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

    #[derive(Clone, Copy)]
    enum FixtureState {
        Ready,
        Running,
        Paused,
        Completed,
    }

    fn model_in(phase: Phase, state: FixtureState) -> Timer {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let mut now = Instant::now();
        if phase == Phase::Break {
            update(&mut timer, Message::Toggle, now);
            now += Duration::from_secs(60);
            update(&mut timer, Message::Tick, now);
            update(&mut timer, Message::Toggle, now);
            update(&mut timer, Message::Reset, now);
        }
        match state {
            FixtureState::Ready => {}
            FixtureState::Running => {
                update(&mut timer, Message::Toggle, now);
            }
            FixtureState::Paused => {
                update(&mut timer, Message::Toggle, now);
                update(&mut timer, Message::Toggle, now);
            }
            FixtureState::Completed => {
                update(&mut timer, Message::Toggle, now);
                update(&mut timer, Message::Tick, now + Duration::from_secs(60));
            }
        }
        timer
    }

    #[test]
    fn default_view_is_readable_and_centered_at_supported_sizes() {
        let model = Timer::new(Config::default());
        for (width, height) in [(60, 12), (61, 13), (73, 15), (80, 24), (81, 25)] {
            let buffer = render(&model, width, height);
            let screen = content(&buffer);
            for expected in [
                "Pomodoro Focus Timer",
                "Fase: Concentrazione",
                "Stato: Pronto",
                "25:00",
                "Spazio: avvia",
                "r: azzera",
                "q / Ctrl+C: esci",
            ] {
                assert!(screen.contains(expected), "Manca: {expected}\n{screen}");
            }

            let position_of = |symbol| {
                buffer
                    .area
                    .positions()
                    .find(|&position| buffer[position].symbol() == symbol)
                    .unwrap()
            };
            let top_left = position_of("╭");
            let bottom_right = position_of("╯");
            assert_eq!(bottom_right.x - top_left.x + 1, width.min(72));
            assert_eq!(bottom_right.y - top_left.y + 1, height.min(14));
            // Con dimensioni dispari i margini possono differire di una cella.
            assert!(top_left.x.abs_diff(width - bottom_right.x - 1) <= 1);
            assert!(top_left.y.abs_diff(height - bottom_right.y - 1) <= 1);

            let first_line = screen
                .lines()
                .position(|line| line.contains("Fase:"))
                .unwrap();
            let last_line = screen
                .lines()
                .position(|line| line.contains("q / Ctrl+C: esci"))
                .unwrap();
            assert_eq!(last_line - first_line + 1, 10);
            let top_padding = first_line - usize::from(top_left.y) - 1;
            let bottom_padding = usize::from(bottom_right.y) - last_line - 1;
            assert!(top_padding.abs_diff(bottom_padding) <= 1);
        }
    }

    #[test]
    fn all_phase_and_state_combinations_are_explicit_at_minimum_size() {
        for phase in [Phase::Focus, Phase::Break] {
            for (state, action) in [
                (FixtureState::Ready, "avvia"),
                (FixtureState::Running, "sospendi"),
                (FixtureState::Paused, "riprendi"),
                (FixtureState::Completed, "avvia fase successiva"),
            ] {
                let model = model_in(phase, state);
                let screen = content(&render(&model, MIN_WIDTH, MIN_HEIGHT));
                assert!(screen.contains(&format!("Fase: {}", phase.label())));
                assert!(screen.contains(&format!("Stato: {}", model.state().label())));
                assert!(screen.contains(&format!("Spazio: {action} | r: azzera")));
                assert!(screen.contains("q / Ctrl+C: esci"));
                assert!(screen.contains(&format_remaining(model.remaining())));
            }
        }
    }

    #[test]
    fn completion_message_persists_and_names_the_next_phase() {
        for phase in [Phase::Focus, Phase::Break] {
            let model = model_in(phase, FixtureState::Completed);
            let first = render(&model, MIN_WIDTH, MIN_HEIGHT);
            assert_eq!(first, render(&model, MIN_WIDTH, MIN_HEIGHT));
            let screen = content(&first);
            assert!(screen.contains(&format!("{} completata.", phase.label())));
            assert!(screen.contains(&format!("Prossima fase: {}.", phase.opposite().label())));
            assert!(screen.contains("00:00"));
        }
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
    fn undersized_terminal_shows_a_warning_without_clipping_required_dimensions() {
        let model = Timer::new(Config::default());
        for (width, height) in [(59, 12), (60, 11), (18, 1), (6, 1), (1, 1)] {
            let screen = content(&render(&model, width, height));
            assert!(!screen.contains("Pomodoro Focus Timer"));
            assert!(!screen.trim().is_empty());
            if width >= 6 {
                assert!(screen.contains("60x12"));
            }
        }
    }

    #[test]
    fn empty_areas_can_be_rendered() {
        let model = Timer::new(Config::default());
        for (width, height) in [(0, 0), (0, 12), (60, 0)] {
            assert!(render(&model, width, height).content.is_empty());
        }
    }

    #[test]
    fn resizing_restores_the_view_and_drawing_never_changes_the_model() {
        let model = model_in(Phase::Break, FixtureState::Running);
        let before = model.clone();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| view(&model, frame)).unwrap();
        let original = terminal.backend().buffer().clone();

        terminal.backend_mut().resize(25, 4);
        terminal.draw(|frame| view(&model, frame)).unwrap();
        assert!(content(terminal.backend().buffer()).contains("60x12"));

        terminal.backend_mut().resize(80, 24);
        terminal.draw(|frame| view(&model, frame)).unwrap();
        assert_eq!(original, *terminal.backend().buffer());
        assert_eq!(model, before);
    }
}
