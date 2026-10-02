//! Conversione degli eventi del terminale in messaggi dell'applicazione.

use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::update::Message;

/// Riconosce soltanto i comandi previsti e soltanto una pressione iniziale.
/// Gli eventi ignorati non sono comandi; il ciclo esegue comunque un `Tick`.
pub fn message_from_event(event: Event) -> Option<Message> {
    let Event::Key(key) = event else {
        return None;
    };
    if key.kind != KeyEventKind::Press {
        return None;
    }

    match (key.code, key.modifiers) {
        (KeyCode::Char(' '), KeyModifiers::NONE) => Some(Message::Toggle),
        (KeyCode::Char('r'), KeyModifiers::NONE) => Some(Message::Reset),
        // su Windows Caps Lock può produrre 'C' anche senza il modificatore Shift.
        (KeyCode::Char('q'), KeyModifiers::NONE)
        | (KeyCode::Char('c' | 'C'), KeyModifiers::CONTROL) => Some(Message::Quit),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyEvent, MouseButton, MouseEvent, MouseEventKind};

    use super::*;

    #[test]
    fn only_documented_key_presses_become_messages() {
        for (key, modifiers, expected) in [
            (' ', KeyModifiers::NONE, Message::Toggle),
            ('r', KeyModifiers::NONE, Message::Reset),
            ('q', KeyModifiers::NONE, Message::Quit),
            ('c', KeyModifiers::CONTROL, Message::Quit),
            ('C', KeyModifiers::CONTROL, Message::Quit),
        ] {
            assert_eq!(
                message_from_event(Event::Key(KeyEvent::new(KeyCode::Char(key), modifiers))),
                Some(expected)
            );
        }
    }

    #[test]
    fn releases_and_repeats_never_produce_commands() {
        for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
            for (key, modifiers) in [
                (' ', KeyModifiers::NONE),
                ('r', KeyModifiers::NONE),
                ('q', KeyModifiers::NONE),
                ('c', KeyModifiers::CONTROL),
                ('C', KeyModifiers::CONTROL),
            ] {
                let event = KeyEvent::new_with_kind(KeyCode::Char(key), modifiers, kind);
                assert_eq!(message_from_event(Event::Key(event)), None);
            }
        }
    }

    #[test]
    fn unrelated_keys_modifiers_and_other_events_are_ignored() {
        for event in [
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            Event::Key(KeyEvent::new(KeyCode::Char('R'), KeyModifiers::SHIFT)),
            Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT)),
            Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
            Event::Resize(40, 8),
            Event::FocusLost,
            Event::FocusGained,
            Event::Paste("q r ".into()),
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 0,
                row: 0,
                modifiers: KeyModifiers::NONE,
            }),
        ] {
            assert_eq!(message_from_event(event), None);
        }
    }
}

