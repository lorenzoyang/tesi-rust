//! Confine degli effetti: terminale, attesa degli eventi e lettura dell'orologio.

use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event};

use crate::{
    input::message_from_event,
    timer::Timer,
    ui::view,
    update::{Message, update},
};

const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Affida a Ratatui l'apertura e il ripristino del terminale, anche in caso di panic.
/// La configurazione deve essere gia' stata caricata dal chiamante.
///
/// Gli errori di input e rendering vengono restituiti al chiamante; Ratatui
/// stampa gli errori di ripristino e genera un panic se l'inizializzazione fallisce.
pub fn run(timer: &mut Timer) -> io::Result<()> {
    ratatui::run(|terminal| {
        run_loop(timer, next_event, Instant::now, |model| {
            terminal.draw(|frame| view(model, frame)).map(|_| ())
        })
    })
}

fn next_event() -> io::Result<Option<Event>> {
    if event::poll(POLL_INTERVAL)? {
        event::read().map(Some)
    } else {
        Ok(None)
    }
}

// le tre funzioni sostituibili permettono di verificare il ciclo senza terminale
// ne' attese. In produzione restano normali chiamate sincrone sullo stesso thread.
fn run_loop(
    timer: &mut Timer,
    mut read_event: impl FnMut() -> io::Result<Option<Event>>,
    mut now: impl FnMut() -> Instant,
    mut draw: impl FnMut(&Timer) -> io::Result<()>,
) -> io::Result<()> {
    draw(timer)?;
    while !timer.should_quit() {
        let event = read_event()?;

        // campionare dopo l'attesa conserva anche il tempo trascorso nel poll.
        let now = now();

        let message = event.and_then(message_from_event).unwrap_or(Message::Tick);

        // la segnalazione persistente è nella vista di Completed
        // qui non sono previsti suoni o notifiche a cui inoltrare l'evento di completamento.
        let _ = update(timer, message, now);
        
        if !timer.should_quit() {
            draw(timer)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    use crate::{config::Config, timer::TimerState};

    use super::*;

    fn key(character: char) -> Option<Event> {
        Some(Event::Key(KeyEvent::new(
            KeyCode::Char(character),
            KeyModifiers::NONE,
        )))
    }

    #[test]
    fn timeout_updates_and_draws_without_keyboard_input() {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let start = Instant::now();
        let mut events = [key(' '), None, None, key('q')].into_iter();
        let mut times = [0, 10, 60, 61]
            .map(|seconds| start + Duration::from_secs(seconds))
            .into_iter();
        let mut frames = Vec::new();
        run_loop(
            &mut timer,
            || Ok(events.next().expect("evento previsto")),
            || times.next().unwrap(),
            |model| {
                frames.push(model.clone());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(frames.len(), 4);
        assert_eq!(frames[2].remaining(), Duration::from_secs(50));
        assert_eq!(frames[3].state(), TimerState::Completed);
        assert!(timer.should_quit());
    }

    #[test]
    fn ignored_events_and_resize_do_not_starve_the_timer() {
        let mut timer = Timer::new(Config::new(1, 1).unwrap());
        let start = Instant::now();
        let mut events = [
            key(' '),
            key('x'),
            Some(Event::Key(KeyEvent::new_with_kind(
                KeyCode::Char(' '),
                KeyModifiers::NONE,
                KeyEventKind::Release,
            ))),
            Some(Event::Resize(1, 1)),
            Some(Event::Key(KeyEvent::new_with_kind(
                KeyCode::Char(' '),
                KeyModifiers::NONE,
                KeyEventKind::Repeat,
            ))),
            Some(Event::FocusLost),
            key('q'),
        ]
        .into_iter();
        let mut times = [0, 10, 20, 30, 59, 60, 61]
            .map(|seconds| start + Duration::from_secs(seconds))
            .into_iter();
        let mut states = Vec::new();
        run_loop(
            &mut timer,
            || Ok(events.next().expect("evento previsto")),
            || times.next().unwrap(),
            |model| {
                states.push(model.state());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(states.len(), 7);
        for state in &states[1..6] {
            assert!(matches!(state, TimerState::Running { .. }));
        }
        assert_eq!(states[6], TimerState::Completed);
        assert!(timer.should_quit());
    }

    #[test]
    fn input_failure_is_returned() {
        let mut timer = Timer::default();
        let result = run_loop(
            &mut timer,
            || Err(io::Error::other("lettura fallita")),
            Instant::now,
            |_| Ok(()),
        );
        assert_eq!(result.unwrap_err().to_string(), "lettura fallita");
    }

    #[test]
    fn rendering_failure_is_returned_before_waiting_for_input() {
        let mut timer = Timer::default();
        let result = run_loop(
            &mut timer,
            || panic!("non deve attendere input"),
            Instant::now,
            |_| Err(io::Error::other("disegno fallito")),
        );
        assert_eq!(result.unwrap_err().to_string(), "disegno fallito");
    }
}
