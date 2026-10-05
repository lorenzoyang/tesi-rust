//! Verifica dell'eseguibile sul percorso di errore precedente all'apertura della TUI.

use std::{
    fs,
    process::{Command, Stdio},
};

#[test]
fn invalid_config_exits_with_a_diagnostic_before_opening_the_tui() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("focus.toml"),
        "focus_minutes = 0\nbreak_minutes = 5\n",
    )
    .unwrap();

    // la directory di lavoro cambia soltanto per il processo figlio.
    let output = Command::new(env!("CARGO_BIN_EXE_pomodoro-timer"))
        .current_dir(directory.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "stdout: {:?}", output.stdout);
    for expected in [
        "configurazione non valida",
        "focus.toml",
        "focus_minutes",
        "valore fuori intervallo",
    ] {
        assert!(stderr.contains(expected), "Manca: {expected}\n{stderr}");
    }
}
