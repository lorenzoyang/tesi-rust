//! Lettura e validazione della configurazione prima di aprire il terminale.

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Durate validate: i campi privati impediscono configurazioni incoerenti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    focus_minutes: u64,
    break_minutes: u64,
}

impl Config {
    /// Costruisce una configurazione con entrambe le durate fra 1 e 180 minuti.
    ///
    /// ```
    /// use pomodoro_timer::config::Config;
    /// use std::time::Duration;
    ///
    /// let config = Config::new(50, 10)?;
    /// assert_eq!(config.focus_duration(), Duration::from_secs(3_000));
    /// assert!(Config::new(0, 10).is_err());
    /// # Ok::<(), pomodoro_timer::config::ConfigError>(())
    /// ```
    pub fn new(focus_minutes: i64, break_minutes: i64) -> Result<Self, ConfigError> {
        Ok(Self {
            focus_minutes: validate_minutes("focus_minutes", focus_minutes)?,
            break_minutes: validate_minutes("break_minutes", break_minutes)?,
        })
    }

    /// Analizza il TOML senza accedere al filesystem.
    pub fn parse(source: &str) -> Result<Self, ConfigError> {
        let table = source.parse::<toml::Table>().map_err(ConfigError::Syntax)?;

        for key in table.keys() {
            if key != "focus_minutes" && key != "break_minutes" {
                return Err(ConfigError::UnknownField(key.clone()));
            }
        }

        let focus_minutes = read_minutes(&table, "focus_minutes")?;
        let break_minutes = read_minutes(&table, "break_minutes")?;
        Self::new(focus_minutes, break_minutes)
    }

    pub fn focus_duration(&self) -> Duration {
        Duration::from_secs(self.focus_minutes * 60)
    }

    pub fn break_duration(&self) -> Duration {
        Duration::from_secs(self.break_minutes * 60)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            break_minutes: 5,
        }
    }
}

fn read_minutes(table: &toml::Table, field: &'static str) -> Result<i64, ConfigError> {
    let value = table.get(field).ok_or(ConfigError::MissingField(field))?;
    value.as_integer().ok_or(ConfigError::InvalidType(field))
}

fn validate_minutes(field: &'static str, value: i64) -> Result<u64, ConfigError> {
    if !(1..=180).contains(&value) {
        return Err(ConfigError::OutOfRange { field, value });
    }

    Ok(value as u64)
}

/// Errori di sintassi e di validazione, indipendenti dal percorso del file.
#[derive(Debug)]
pub enum ConfigError {
    Syntax(toml::de::Error),
    UnknownField(String),
    MissingField(&'static str),
    InvalidType(&'static str),
    OutOfRange { field: &'static str, value: i64 },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(source) => write!(formatter, "sintassi TOML non valida: {source}"),
            Self::UnknownField(field) => write!(formatter, "campo sconosciuto '{field}'"),
            Self::MissingField(field) => write!(formatter, "campo obbligatorio mancante '{field}'"),
            Self::InvalidType(field) => {
                write!(
                    formatter,
                    "tipo non valido per '{field}': e' richiesto un intero da 1 a 180 minuti"
                )
            }
            Self::OutOfRange { field, value } => write!(
                formatter,
                "valore fuori intervallo per '{field}': {value}; sono ammessi da 1 a 180 minuti"
            ),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Syntax(source) => Some(source),
            _ => None,
        }
    }
}

/// Errore di caricamento con il percorso e la causa originale.
#[derive(Debug)]
pub enum LoadError {
    Read { path: PathBuf, source: io::Error },
    Invalid { path: PathBuf, source: ConfigError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(
                formatter,
                "impossibile leggere la configurazione '{}': {source}",
                path.display()
            ),
            Self::Invalid { path, source } => write!(
                formatter,
                "configurazione non valida '{}': {source}",
                path.display()
            ),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Invalid { source, .. } => Some(source),
        }
    }
}

/// Legge una sola volta il file; usa 25/5 soltanto se il percorso e' assente.
pub fn load(path: &Path) -> Result<Config, LoadError> {
    load_with(
        path,
        |path| fs::read_to_string(path),
        |path| fs::symlink_metadata(path).map(|_| ()),
    )
}

fn load_with(
    path: &Path,
    read: impl FnOnce(&Path) -> io::Result<String>,
    check_entry: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<Config, LoadError> {
    match read(path) {
        Ok(content) => Config::parse(&content).map_err(|config_error| LoadError::Invalid {
            path: path.to_path_buf(),
            source: config_error,
        }),
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            // read_to_string segue i link: NotFound puo' indicare un link pendente,
            // che e' una configurazione presente ma illeggibile, non un file assente.
            // controlliamo se il percorso esiste senza seguire i link, per distinguere i casi.
            match check_entry(path) {
                Err(metadata_error) if metadata_error.kind() == io::ErrorKind::NotFound => {
                    Ok(Config::default())
                }
                // ok, il link esiste ma non e' leggibile, ma la lettura e' comunque fallita con NotFound
                Ok(_) => Err(LoadError::Read {
                    path: path.to_path_buf(),
                    source,
                }),
                // se fallisce per un altro motivo
                Err(source) => Err(LoadError::Read {
                    path: path.to_path_buf(),
                    source,
                }),
            }
        }
        // qualsiasi altro errore di lettura
        Err(source) => Err(LoadError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_durations(config: Config, focus_minutes: u64, break_minutes: u64) {
        assert_eq!(
            config.focus_duration(),
            Duration::from_secs(focus_minutes * 60)
        );
        assert_eq!(
            config.break_duration(),
            Duration::from_secs(break_minutes * 60)
        );
    }

    #[test]
    fn new_accepts_valid_values() {
        let config = Config::new(25, 5).unwrap();

        assert_durations(config, 25, 5);
    }

    #[test]
    fn default_uses_standard_pomodoro_durations() {
        let config = Config::default();

        assert_durations(config, 25, 5);
    }

    #[test]
    fn new_accepts_boundary_values() {
        let minimum = Config::new(1, 1).unwrap();
        assert_durations(minimum, 1, 1);

        let maximum = Config::new(180, 180).unwrap();
        assert_durations(maximum, 180, 180);
    }

    #[test]
    fn new_rejects_out_of_range_values() {
        for (focus, rest, expected_field, expected_value) in [
            (-1, 5, "focus_minutes", -1),
            (0, 5, "focus_minutes", 0),
            (181, 5, "focus_minutes", 181),
            (25, -1, "break_minutes", -1),
            (25, 0, "break_minutes", 0),
            (25, 181, "break_minutes", 181),
        ] {
            assert!(
                matches!(
                    Config::new(focus, rest),
                    Err(ConfigError::OutOfRange { field, value })
                        if field == expected_field && value == expected_value
                ),
                "focus={focus}, break={rest}"
            );
        }
    }

    #[test]
    fn parse_accepts_custom_durations() {
        let config = Config::parse("focus_minutes = 50\nbreak_minutes = 10").unwrap();

        assert_durations(config, 50, 10);
    }

    #[test]
    fn parse_rejects_missing_fields() {
        for (source, expected_field) in [
            ("break_minutes = 5", "focus_minutes"),
            ("focus_minutes = 25", "break_minutes"),
        ] {
            assert!(
                matches!(
                    Config::parse(source),
                    Err(ConfigError::MissingField(field)) if field == expected_field
                ),
                "source={source:?}"
            );
        }
    }

    #[test]
    fn parse_rejects_unknown_fields() {
        let source = "focus_minutes = 25\nbreak_minutes = 5\nextra_minutes = 10";

        assert!(matches!(
            Config::parse(source),
            Err(ConfigError::UnknownField(field)) if field == "extra_minutes"
        ));
    }

    #[test]
    fn parse_rejects_non_integer_values() {
        for (source, expected_field) in [
            ("focus_minutes = '25'\nbreak_minutes = 5", "focus_minutes"),
            ("focus_minutes = 25\nbreak_minutes = 5.0", "break_minutes"),
        ] {
            assert!(
                matches!(
                    Config::parse(source),
                    Err(ConfigError::InvalidType(field)) if field == expected_field
                ),
                "source={source:?}"
            );
        }
    }

    #[test]
    fn parse_rejects_out_of_range_values() {
        for (source, expected_field, expected_value) in [
            ("focus_minutes = 0\nbreak_minutes = 5", "focus_minutes", 0),
            (
                "focus_minutes = 25\nbreak_minutes = 181",
                "break_minutes",
                181,
            ),
        ] {
            assert!(
                matches!(
                    Config::parse(source),
                    Err(ConfigError::OutOfRange { field, value })
                        if field == expected_field && value == expected_value
                ),
                "source={source:?}"
            );
        }
    }

    #[test]
    fn parse_rejects_invalid_toml_syntax() {
        let source = "focus_minutes = [\nbreak_minutes = 5";

        assert!(matches!(Config::parse(source), Err(ConfigError::Syntax(_))));
    }

    #[test]
    fn read_permission_denied_is_not_replaced_with_defaults() {
        let path = Path::new("focus.toml");
        let error = load_with(
            path,
            |_| {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "accesso negato simulato",
                ))
            },
            |_| panic!("Il controllo dei metadati non deve essere chiamato"),
        )
        .unwrap_err();

        assert!(matches!(
            &error,
            LoadError::Read { source, .. } if source.kind() == io::ErrorKind::PermissionDenied
        ));
        assert!(error.to_string().contains("focus.toml"));
        assert!(error.to_string().contains("accesso negato simulato"));
        assert!(error.source().is_some());
    }

    #[test]
    fn not_found_for_an_existing_entry_is_not_replaced_with_defaults() {
        let path = Path::new("focus.toml");

        let error = load_with(
            path,
            |_| {
                Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "destinazione assente simulata",
                ))
            },
            |_| Ok(()),
        )
        .unwrap_err();

        assert!(matches!(
            error,
            LoadError::Read { source, .. } if source.kind() == io::ErrorKind::NotFound
        ));
    }
}
