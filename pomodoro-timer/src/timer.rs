//! Dati del timer. Soltanto il modulo `update` applica le transizioni.

// un sottomodulo puo' accedere ai campi privati del modulo padre.
// gli altri moduli della crate devono passare dall'API di aggiornamento.
pub mod update;

use std::time::{Duration, Instant};

use crate::config::Config;

/// Fase corrente; la sospensione non e' una fase distinta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Focus,
    Break,
}

impl Phase {
    pub fn opposite(self) -> Self {
        match self {
            Self::Focus => Self::Break,
            Self::Break => Self::Focus,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Focus => "Concentrazione",
            Self::Break => "Pausa",
        }
    }
}

/// Ogni variante contiene soltanto i dati necessari a quello stato.
///
/// Per esempio, un timer sospeso non conserva un istante da cui sottrarre tempo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Ready,
    Running {
        remaining: Duration,
        last_update: Instant,
    },
    Paused {
        remaining: Duration,
    },
    Completed,
}

impl TimerState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "Pronto",
            Self::Running { .. } => "In esecuzione",
            Self::Paused { .. } => "Sospeso",
            Self::Completed => "Completato",
        }
    }
}

/// Stato posseduto dal ciclo applicativo e prestato in sola lettura alla vista.
///
/// I campi sono privati a questo modulo e ai suoi discendenti, incluso `update`.
/// Gli altri moduli, anche nella stessa crate, usano i messaggi per cambiare stato.
///
/// ```
/// use std::time::Duration;
/// use pomodoro_timer::{config::Config, timer::{Timer, Phase, TimerState}};
///
/// let timer = Timer::new(Config::default());
/// assert_eq!(timer.phase(), Phase::Focus);
/// assert_eq!(timer.state(), TimerState::Ready);
/// assert_eq!(timer.remaining(), Duration::from_secs(25 * 60));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    config: Config,
    phase: Phase,
    state: TimerState,
    should_quit: bool,
}

impl Timer {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            phase: Phase::Focus,
            state: TimerState::Ready,
            should_quit: false,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn state(&self) -> TimerState {
        self.state
    }

    /// Residuo all'ultimo aggiornamento, senza consultare l'orologio.
    pub fn remaining(&self) -> Duration {
        match self.state {
            TimerState::Ready => self.phase_duration(),
            TimerState::Running { remaining, .. } | TimerState::Paused { remaining } => remaining,
            TimerState::Completed => Duration::ZERO,
        }
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    fn phase_duration(&self) -> Duration {
        match self.phase {
            Phase::Focus => self.config.focus_duration(),
            Phase::Break => self.config.break_duration(),
        }
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new(Config::default())
    }
}
