//! Pomodoro Focus Timer: dominio verificabile senza un terminale interattivo.
//!
//! Il tempo entra nell'applicazione come dato di [`update::update`]; la vista
//! legge soltanto il modello. Il binario collega queste parti agli effetti I/O.

pub mod config;
pub mod input;
pub mod timer;

// conserva il percorso pubblico `crate::update` separando l'API dalla posizione
// del modulo, che è figlio di `model` per poter accedere ai suoi campi privati.
pub use timer::update;
