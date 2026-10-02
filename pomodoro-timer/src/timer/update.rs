//! Transizioni deterministiche: nessun accesso a file, terminale o clock globale.

use std::time::Instant;

use super::{Phase, Timer, TimerState};

/// Intenzioni del programma, indipendenti dai tasti usati per esprimerle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Tick,
    Toggle,
    Reset,
    Quit,
}

/// Aggiorna prima il tempo, poi interpreta il messaggio nello stato risultante.
///
/// Il chiamante fornisce istanti monotoni. Il valore restituito segnala la fase
/// appena completata una sola volta; i tick successivi restituiscono `None`.
/// La vista mostra invece il messaggio persistente derivandolo da `Completed`.
///
/// ```
/// use std::time::{Duration, Instant};
/// use pomodoro_timer::{timer::Timer, update::{update, Message}};
///
/// let mut timer = Timer::default(); // phase Focus, state Ready, 25 minuti rimanenti  
/// let start = Instant::now();
/// update(&mut timer, Message::Toggle, start);
/// update(&mut timer, Message::Toggle, start + Duration::from_secs(10 * 60)); // 10 minuti dopo, pausa
/// update(&mut timer, Message::Tick, start + Duration::from_secs(70 * 60)); // 70 minuti dopo l'inizio
/// assert_eq!(timer.remaining(), Duration::from_secs(15 * 60));
/// ```
pub fn update(timer: &mut Timer, message: Message, now: Instant) -> Option<Phase> {
    if timer.should_quit {
        return None;
    }

    // la scadenza ha precedenza anche su Spazio: un comando arrivato tardi
    // deve agire su Completato, non sospendere un timer già terminato.
    let completed = advance_time(timer, now);

    match message {
        Message::Tick => {}
        Message::Toggle => {
            timer.state = match timer.state {
                TimerState::Ready => TimerState::Running {
                    remaining: timer.phase_duration(),
                    last_update: now,
                },
                TimerState::Running { remaining, .. } => TimerState::Paused { remaining },
                TimerState::Paused { remaining } => TimerState::Running {
                    remaining,
                    last_update: now,
                },
                TimerState::Completed => {
                    timer.phase = timer.phase.opposite();
                    TimerState::Running {
                        remaining: timer.phase_duration(),
                        last_update: now,
                    }
                }
            };
        }
        Message::Reset => timer.state = TimerState::Ready,
        Message::Quit => timer.should_quit = true,
    }

    completed
}

fn advance_time(timer: &mut Timer, now: Instant) -> Option<Phase> {
    if let TimerState::Running {
        remaining,
        last_update,
    } = timer.state
    {
        let remaining = remaining.saturating_sub(now.duration_since(last_update));
        if remaining.is_zero() {
            timer.state = TimerState::Completed;
            return Some(timer.phase);
        }
        timer.state = TimerState::Running {
            remaining,
            last_update: now,
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::config::Config;

    use super::*;

    #[test]
    fn ready_does_not_count_time() {
        let mut timer = Timer::default();
        let now = Instant::now();
        assert_eq!(update(&mut timer, Message::Tick, now), None);
        update(&mut timer, Message::Tick, now + Duration::from_secs(10_000));
        assert_eq!(timer.state(), TimerState::Ready);
        assert_eq!(timer.phase(), Phase::Focus);
        assert_eq!(timer.remaining(), Duration::from_secs(25 * 60));
    }

    #[test]
    fn delayed_update_uses_elapsed_time() {
        let mut timer = Timer::default();
        let now = Instant::now();
        update(&mut timer, Message::Toggle, now);
        update(
            &mut timer,
            Message::Tick,
            now + Duration::from_secs(10 * 60),
        );
        assert_eq!(timer.remaining(), Duration::from_secs(15 * 60));
    }

    #[test]
    fn pause_excludes_waiting_time_and_resume_continues() {
        let mut timer = Timer::default();
        let start = Instant::now();

        update(&mut timer, Message::Toggle, start);
        let pause_at = start + Duration::from_secs(10 * 60);
        update(&mut timer, Message::Toggle, pause_at);

        assert_eq!(
            timer.state(),
            TimerState::Paused {
                remaining: Duration::from_secs(15 * 60),
            }
        );

        let resume_at = pause_at + Duration::from_secs(60 * 60);
        update(&mut timer, Message::Tick, resume_at);

        assert_eq!(timer.remaining(), Duration::from_secs(15 * 60));

        // riprende il timer.
        update(&mut timer, Message::Toggle, resume_at);
        let one_minute_later = resume_at + Duration::from_secs(60);
        update(&mut timer, Message::Tick, one_minute_later);

        assert_eq!(timer.remaining(), Duration::from_secs(14 * 60));
    }

    #[test]
    fn completion_boundary_and_signal_are_exact() {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let now = Instant::now();
        let deadline = now + Duration::from_secs(60);
        update(&mut timer, Message::Toggle, now);
        assert_eq!(
            update(
                &mut timer,
                Message::Tick,
                deadline - Duration::from_nanos(1)
            ),
            None
        );
        assert_eq!(timer.remaining(), Duration::from_nanos(1));
        assert!(matches!(timer.state(), TimerState::Running { .. }));
        assert_eq!(
            update(&mut timer, Message::Tick, deadline),
            Some(Phase::Focus)
        );
        assert_eq!(timer.state(), TimerState::Completed);
        assert_eq!(timer.remaining(), Duration::ZERO);
        assert_eq!(
            update(
                &mut timer,
                Message::Tick,
                deadline + Duration::from_secs(1000)
            ),
            None
        );
        assert_eq!(timer.state(), TimerState::Completed);
    }

    #[test]
    fn reset_restores_current_phase() {
        let mut timer = Timer::new(Config::new(1, 2).unwrap());
        let now = Instant::now();

        update(&mut timer, Message::Toggle, now);
        update(&mut timer, Message::Tick, now + Duration::from_secs(10));
        update(&mut timer, Message::Reset, now + Duration::from_secs(10));

        assert_eq!(timer.phase(), Phase::Focus);
        assert_eq!(timer.state(), TimerState::Ready);
        assert_eq!(timer.remaining(), Duration::from_secs(60));
    }

    #[test]
    fn reset_does_not_change_break_to_focus() {
        let mut timer = Timer::new(Config::new(1, 2).unwrap());
        let now = Instant::now();

        // completa il Focus e avvia il Break.
        update(&mut timer, Message::Toggle, now);
        update(&mut timer, Message::Toggle, now + Duration::from_secs(60));

        // reset del Break.
        update(&mut timer, Message::Reset, now + Duration::from_secs(60));

        assert_eq!(timer.phase(), Phase::Break);
        assert_eq!(timer.state(), TimerState::Ready);
        assert_eq!(timer.remaining(), Duration::from_secs(120));
    }

    #[test]
    fn late_reset_completes_then_resets_the_same_phase() {
        let mut timer = Timer::new(Config::new(1, 2).unwrap());
        let now = Instant::now();
        update(&mut timer, Message::Toggle, now);
        assert_eq!(
            update(&mut timer, Message::Reset, now + Duration::from_secs(60)),
            Some(Phase::Focus)
        );
        assert_eq!(timer.phase(), Phase::Focus);
        assert_eq!(timer.state(), TimerState::Ready);
        assert_eq!(timer.remaining(), Duration::from_secs(60));
    }

    #[test]
    fn quit_stops_future_updates() {
        let mut timer = Timer::default();
        let now = Instant::now();

        update(&mut timer, Message::Toggle, now);
        update(&mut timer, Message::Quit, now);

        assert!(timer.should_quit());

        let snapshot = timer.clone();

        update(&mut timer, Message::Toggle, now + Duration::from_secs(1000));

        assert_eq!(timer, snapshot);
    }
}
