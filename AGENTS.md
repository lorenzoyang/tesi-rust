# Repository Guidelines

## Project Structure & Module Organization

- `pomodoro-timer/` is the Rust 2024 application crate. In `src/`, `timer.rs` holds the model, `timer/update.rs` implements transitions, `input.rs` maps events, `ui.rs` renders, `tui.rs` manages the terminal, and `config.rs` validates configuration. `lib.rs` exposes the library; `main.rs` handles startup.
- Unit tests live beside implementation code; `pomodoro-timer/tests/` contains integration and executable startup tests.
- `markdown/` contains Italian thesis chapters (`4.capitolo-4.md`); `markdown/img/` stores illustrations.
- `ThesisGuide/` contains LaTeX sources: `Thesis.tex`, `Chapters/`, `Figures/`, and `Bibliography.bib`.
- `presentazione/` contains the defence slides (`.pptx` and `.pdf`), the speech in `discorso.md`, and the generator in `build/`.

## Build, Test, and Development Commands

Run Rust commands from `pomodoro-timer/` (there is no root Cargo workspace):

- `cargo build` compiles the application.
- `cargo run` launches the interactive terminal interface.
- `cargo test` runs unit, integration, and documentation tests.
- `cargo test --test integration` runs integration scenarios; `cargo test --test startup` checks executable startup errors.
- `cargo fmt --check` checks formatting; `cargo fmt` applies it.
- `cargo clippy --all-targets` checks library, binary, and test code for lint findings.

From `ThesisGuide/`, run `latexmk -pdf -interaction=nonstopmode -halt-on-error Thesis.tex` to build the thesis. A complete LaTeX installation with `minted` and `latexminted` is required.

From `presentazione/build/`, run `npm install` and `node genera.js` to regenerate the slides; the script copies `discorso.md` into the speaker notes and rewrites the `.pptx` from scratch, so manual PowerPoint edits are lost. Then `pwsh -File esporta.ps1`, which requires Microsoft PowerPoint, embeds the fonts and exports the PDF.

## Coding Style & Naming Conventions

Use standard rustfmt formatting and four-space indentation. Use `snake_case` for modules, functions, and variables, `PascalCase` for types, and `SCREAMING_SNAKE_CASE` for constants. Preserve the separation between timer transitions, rendering, and terminal I/O. Follow the existing Italian prose, documentation comments, and user-facing diagnostics.

## Testing Guidelines

Use Rust's built-in `#[test]` framework and descriptive behavior names such as `invalid_config_exits_with_a_diagnostic_before_opening_the_tui`. Cover changed behavior and relevant boundary/error cases. Prefer explicit `Instant` offsets, Ratatui `TestBackend`, and `tempfile` fixtures over sleeps or real terminal dependencies. No numerical coverage threshold is configured.

## Commit & Pull Request Guidelines

Follow the short, descriptive, mostly Italian subjects in history, optionally prefixed by the affected area: `config.rs: aggiunti test cases` or `capitolo 3: revisione`. Keep commits focused. PRs should describe the change, identify affected chapters/modules, report validation, and link relevant issues when available. Include screenshots for terminal UI or thesis layout changes.

## Thesis & Local Configuration

Markdown and LaTeX are synchronized manually; update corresponding content when applicable. Keep chapter examples consistent with the Rust implementation. Keep generated Cargo/LaTeX outputs and local `focus.toml` uncommitted. The optional configuration uses `focus_minutes` and `break_minutes` (integers 1–180); absent configuration defaults to 25/5 minutes.
