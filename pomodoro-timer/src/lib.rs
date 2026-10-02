//! Pomodoro Focus Timer: dominio verificabile senza un terminale interattivo.

pub mod config;
pub mod input;
pub mod timer;
pub mod tui;
pub mod ui;

// conserva il percorso pubblico `crate::update` separando l'API dalla posizione
// del modulo, che e' figlio di `model` per poter accedere ai suoi campi privati.
pub use timer::update;
