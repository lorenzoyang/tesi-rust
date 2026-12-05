# Progettazione, sviluppo e testing in Rust: un caso di studio

Questo repository contiene la mia tesi di laurea triennale in Informatica,
discussa all'Università degli Studi di Firenze (anno accademico 2025–2026,
relatore prof. Lorenzo Bettini), e il programma che ne è il caso di studio.

La tesi studia come le caratteristiche di Rust influenzano la progettazione, lo
sviluppo e il testing di un programma. La domanda di fondo è semplice: che cosa
garantisce il compilatore, e che cosa resta invece compito del programmatore e
dei test? Come termine di paragone uso Java.

Il caso di studio è un Pomodoro Timer: un piccolo programma per il terminale che
alterna fasi di concentrazione e di pausa.

- [Tesi (PDF)](ThesisGuide/YangLorenzo.pdf)
- [Riassunto (PDF)](ThesisGuide/YangLorenzo_Riassunto.pdf)
- [Presentazione (PDF)](presentazione/YangLorenzo_Presentazione.pdf)

![Il Pomodoro Timer all'avvio](markdown/img/pt-tui-concentrazione.png)

## Il Pomodoro Timer

Il codice è nella cartella [`pomodoro-timer/`](pomodoro-timer/). L'interfaccia
usa [Ratatui](https://ratatui.rs/) e [Crossterm](https://github.com/crossterm-rs/crossterm).

### Avvio

Serve una versione recente di Rust con Cargo: il progetto usa l'edizione 2024.

```sh
cd pomodoro-timer
cargo run
```

Il terminale deve misurare almeno 60 × 12 caratteri; se è più piccolo, il
programma lo segnala.

### Comandi

| Tasto              | Azione                                                                   |
| ------------------ | ------------------------------------------------------------------------ |
| Spazio             | avvia, sospende o riprende il timer; a fine fase, avvia quella successiva |
| `r`                | riporta la fase corrente all'inizio                                      |
| `q` oppure Ctrl+C  | esce dal programma                                                       |

### Configurazione

Senza configurazione, la concentrazione dura 25 minuti e la pausa 5. Per
cambiare le durate, crea un file `focus.toml` nella cartella da cui avvii il
programma:

```toml
focus_minutes = 50
break_minutes = 10
```

Servono tutti e due i campi, con numeri interi da 1 a 180. Se il file non è
valido, il programma non apre l'interfaccia e stampa il motivo dell'errore.

### Test

```sh
cd pomodoro-timer
cargo test
```

Ci sono test unitari, test della documentazione e test di integrazione. Non
usano un terminale vero e non aspettano il passare del tempo reale.

## La tesi

I sorgenti LaTeX sono nella cartella [`ThesisGuide/`](ThesisGuide/) e usano il
template del corso di laurea. Per compilarli serve una distribuzione LaTeX
completa, con il pacchetto `minted`:

```sh
cd ThesisGuide
latexmk -pdf -interaction=nonstopmode -halt-on-error Thesis.tex
```

Nella cartella [`markdown/`](markdown/) ci sono gli stessi capitoli in Markdown.

## Struttura del repository

```text
pomodoro-timer/   il programma in Rust
ThesisGuide/      la tesi in LaTeX e i PDF
markdown/         i capitoli della tesi in Markdown
presentazione/    le slide della discussione
```

## Licenza

Il repository è distribuito con licenza MIT: i dettagli sono nel file
[`LICENSE`](LICENSE). I file presi da altri mantengono la loro licenza: per
esempio `classicthesis.sty` (GPL), il logo dell'Università di Firenze e il logo
di Rust.
