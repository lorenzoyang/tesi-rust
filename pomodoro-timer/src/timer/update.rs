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
        let mut model = Timer::default();
        let now = Instant::now();
        assert_eq!(update(&mut model, Message::Tick, now), None);
        update(&mut model, Message::Tick, now + Duration::from_secs(10_000));
        assert_eq!(model.state(), TimerState::Ready);
        assert_eq!(model.phase(), Phase::Focus);
        assert_eq!(model.remaining(), Duration::from_secs(25 * 60));
    }

    #[test]
    fn delayed_update_uses_elapsed_time() {
        let mut model = Timer::default();
        let now = Instant::now();
        update(&mut model, Message::Toggle, now);
        update(
            &mut model,
            Message::Tick,
            now + Duration::from_secs(10 * 60),
        );
        assert_eq!(model.remaining(), Duration::from_secs(15 * 60));
    }

    #[test]
    fn tick_frequency_does_not_change_the_result() {
        let now = Instant::now();
        let mut sparse = Timer::default();
        let mut frequent = Timer::default();
        update(&mut sparse, Message::Toggle, now);
        update(&mut frequent, Message::Toggle, now);
        update(&mut sparse, Message::Tick, now + Duration::from_secs(600));
        for milliseconds in [1, 237, 999, 1234, 100_000, 599_999, 600_000] {
            update(
                &mut frequent,
                Message::Tick,
                now + Duration::from_millis(milliseconds),
            );
        }
        assert_eq!(sparse, frequent);
    }

    #[test]
    fn pause_excludes_waiting_time_and_resume_continues() {
        let mut model = Timer::default();
        let now = Instant::now();
        update(&mut model, Message::Toggle, now);
        update(&mut model, Message::Toggle, now + Duration::from_secs(600));
        update(&mut model, Message::Tick, now + Duration::from_secs(4200));
        assert_eq!(
            model.state(),
            TimerState::Paused {
                remaining: Duration::from_secs(900)
            }
        );
        update(&mut model, Message::Toggle, now + Duration::from_secs(4200));
        update(&mut model, Message::Tick, now + Duration::from_secs(4260));
        assert_eq!(model.remaining(), Duration::from_secs(840));
    }

    #[test]
    fn repeated_fractional_pauses_preserve_exact_remaining_time() {
        let mut model = Timer::new(Config::new(1, 1).unwrap());
        let now = Instant::now();
        update(&mut model, Message::Toggle, now);
        update(
            &mut model,
            Message::Toggle,
            now + Duration::from_millis(250),
        );
        assert_eq!(model.remaining(), Duration::from_millis(59_750));
        update(
            &mut model,
            Message::Toggle,
            now + Duration::from_millis(100_250),
        );
        update(
            &mut model,
            Message::Toggle,
            now + Duration::from_millis(100_875),
        );
        assert_eq!(model.remaining(), Duration::from_millis(59_125));
        update(
            &mut model,
            Message::Toggle,
            now + Duration::from_millis(200_000),
        );
        assert_eq!(
            update(
                &mut model,
                Message::Tick,
                now + Duration::from_millis(259_125)
            ),
            Some(Phase::Focus)
        );
    }

    #[test]
    fn completion_boundary_and_signal_are_exact() {
        let mut model = Timer::new(Config::new(1, 1).unwrap());
        let now = Instant::now();
        let deadline = now + Duration::from_secs(60);
        update(&mut model, Message::Toggle, now);
        assert_eq!(
            update(
                &mut model,
                Message::Tick,
                deadline - Duration::from_nanos(1)
            ),
            None
        );
        assert_eq!(model.remaining(), Duration::from_nanos(1));
        assert!(matches!(model.state(), TimerState::Running { .. }));
        assert_eq!(
            update(&mut model, Message::Tick, deadline),
            Some(Phase::Focus)
        );
        assert_eq!(model.state(), TimerState::Completed);
        assert_eq!(model.remaining(), Duration::ZERO);
        assert_eq!(
            update(
                &mut model,
                Message::Tick,
                deadline + Duration::from_secs(1000)
            ),
            None
        );
        assert_eq!(model.state(), TimerState::Completed);
    }

    #[test]
    fn late_tick_finishes_only_one_phase_then_space_alternates() {
        let mut model = Timer::new(Config::new(1, 2).unwrap());
        let mut now = Instant::now();
        update(&mut model, Message::Toggle, now);
        now += Duration::from_secs(10_000);
        assert_eq!(update(&mut model, Message::Tick, now), Some(Phase::Focus));
        assert_eq!(model.phase(), Phase::Focus);
        assert_eq!(model.state(), TimerState::Completed);
        assert_eq!(update(&mut model, Message::Toggle, now), None);
        assert_eq!(model.phase(), Phase::Break);
        assert_eq!(model.remaining(), Duration::from_secs(120));
        now += Duration::from_secs(120);
        assert_eq!(update(&mut model, Message::Tick, now), Some(Phase::Break));
        update(&mut model, Message::Toggle, now);
        assert_eq!(model.phase(), Phase::Focus);
        assert_eq!(model.remaining(), Duration::from_secs(60));
    }

    #[test]
    fn toggle_at_or_after_deadline_starts_the_opposite_phase() {
        for seconds in [60, 61, 10_000] {
            let mut model = Timer::new(Config::new(1, 2).unwrap());
            let now = Instant::now();
            update(&mut model, Message::Toggle, now);
            assert_eq!(
                update(
                    &mut model,
                    Message::Toggle,
                    now + Duration::from_secs(seconds)
                ),
                Some(Phase::Focus)
            );
            assert_eq!(model.phase(), Phase::Break);
            assert_eq!(model.remaining(), Duration::from_secs(120));
            assert!(matches!(model.state(), TimerState::Running { .. }));
        }
    }

    fn scenario(phase: Phase, state_index: usize) -> (Timer, Instant) {
        let mut model = Timer::new(Config::new(1, 2).unwrap());
        let mut now = Instant::now();
        if phase == Phase::Break {
            update(&mut model, Message::Toggle, now);
            now += Duration::from_secs(60);
            update(&mut model, Message::Toggle, now);
            update(&mut model, Message::Reset, now);
        }
        if state_index > 0 {
            update(&mut model, Message::Toggle, now);
            now += Duration::from_secs(10);
            update(&mut model, Message::Tick, now);
        }
        if state_index == 2 {
            update(&mut model, Message::Toggle, now);
        } else if state_index == 3 {
            now += Duration::from_secs(120);
            update(&mut model, Message::Tick, now);
        }
        (model, now)
    }

    #[test]
    fn reset_from_every_state_preserves_both_phases() {
        for phase in [Phase::Focus, Phase::Break] {
            for state in 0..4 {
                let (mut model, now) = scenario(phase, state);
                update(&mut model, Message::Reset, now);
                assert_eq!(model.phase(), phase);
                assert_eq!(model.state(), TimerState::Ready);
                assert_eq!(
                    model.remaining(),
                    Duration::from_secs(if phase == Phase::Focus { 60 } else { 120 })
                );
            }
        }
    }

    #[test]
    fn late_reset_completes_then_resets_the_same_phase() {
        let mut model = Timer::new(Config::new(1, 2).unwrap());
        let now = Instant::now();
        update(&mut model, Message::Toggle, now);
        assert_eq!(
            update(&mut model, Message::Reset, now + Duration::from_secs(60)),
            Some(Phase::Focus)
        );
        assert_eq!(model.phase(), Phase::Focus);
        assert_eq!(model.state(), TimerState::Ready);
        assert_eq!(model.remaining(), Duration::from_secs(60));
    }

    #[test]
    fn quit_is_available_from_every_state_and_stops_updates() {
        for phase in [Phase::Focus, Phase::Break] {
            for state in 0..4 {
                let (mut model, now) = scenario(phase, state);
                update(&mut model, Message::Quit, now);
                assert!(model.should_quit());
                let snapshot = model.clone();
                update(&mut model, Message::Toggle, now + Duration::from_secs(1000));
                assert_eq!(model, snapshot);
            }
        }
    }
}
