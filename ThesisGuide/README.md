# Tesi di Lorenzo Yang

Il documento usa il template del Corso di Laurea in Informatica dell'Università degli Studi di Firenze. I capitoli da 2 a 6 corrispondono ai Markdown in `../markdown/`; i capitoli 1 (Introduzione) e 7 (Conclusioni) contengono per ora soltanto il titolo e un'etichetta per i riferimenti.

## Compilazione

Da questa cartella, con una distribuzione LaTeX completa (verificato con TeX Live 2026):

```sh
latexmk -pdf -interaction=nonstopmode -halt-on-error Thesis.tex
```

Il risultato è `Thesis.pdf`. `latexmk` esegue automaticamente pdfLaTeX, BibTeX e le passate necessarie per indice, bibliografia e riferimenti. I soli listati Rust usano `minted` con il tema `default`; Bash e alberi delle directory restano in `listings`. TeX Live 2026 esegue `latexminted` tramite la shell ristretta predefinita: il comando sopra non richiede `-shell-escape`. Occorrono il pacchetto `minted` e il suo eseguibile `latexminted`, già presenti nell’installazione verificata. Non servono Pandoc o Mermaid.

In alternativa, eseguire `pdflatex Thesis.tex`, `bibtex Thesis`, poi altre due volte `pdflatex Thesis.tex`.

Per rimuovere i file ausiliari mantenendo il PDF:

```sh
latexmk -c Thesis.tex
```

Gli ausiliari sono esclusi da Git tramite `.gitignore`; `Thesis.pdf` non è escluso. Gli avvisi di compatibilità tra ClassicThesis e KOMA-Script ereditati dal template non impediscono la compilazione.

## Dove intervenire

- `Thesis.tex`: titolo italiano e inglese provvisori, autore, relatore, anno accademico e ordine dei capitoli. Gli stessi dati alimentano il frontespizio e i metadati del PDF.
- `Chapters/`: un file per capitolo, con numerazione automatica. Per completare i capitoli ancora vuoti, scrivere dopo la rispettiva etichetta. Le etichette di capitoli e sezioni hanno nomi descrittivi (per esempio `cap:rust` o `sec:ciclo-applicativo`), indipendenti dalla numerazione.
- `Typesetting.tex`: colorazione Rust in `\setminted[rust]` (tema `default`), stile dei listati Bash e testo, caratteri degli alberi delle directory e macro `\code{...}` per il codice nel testo. Definisce anche l'ambiente `listatobreve`, da usare attorno ai listati brevi che non devono dividersi tra due pagine; i listati lunghi restano semplici ambienti `minted` e possono proseguire nella pagina successiva.
- `Figures/`: copie delle cinque immagini usate nei Markdown e sorgenti TikZ dei quattro diagrammi.
- `Bibliography.bib`: 54 fonti, deduplicate per documento, richiamate con `\cite{chiave}`. Il Rust Book (copia di Rust 1.97.0) e la JLS sono voci uniche, richiamate sempre con la sezione, per esempio `\cite[sezione 4.2]{rust-book}`. Le precisazioni su sezioni e metodi restano nei richiami. I campi `key` servono all'ordinamento delle fonti senza autore; non attribuiscono la paternità delle pagine.
- `FrontMatter/TitlePage.tex`, `classicthesis.sty` e `logo/`: frontespizio, stile e logo del template universitario.

Markdown e LaTeX non sono sincronizzati automaticamente: le modifiche ai Markdown in `../markdown/` vanno riportate anche nei sorgenti LaTeX, e viceversa. Nei Markdown i rinvii a capitoli e sezioni sono numeri scritti a mano; in LaTeX usano `\ref`.

## Struttura

- `01-Introduzione.tex`: introduzione, da scrivere.
- `02-Rust.tex`: caratteristiche principali di Rust, confrontate con Java.
- `03-CasoDiStudio.tex`: requisiti del Pomodoro Timer, Cargo e Ratatui.
- `04-Progettazione.tex`: modellazione, responsabilità dei moduli e ciclo applicativo.
- `05-Testing.tex`: test unitari, della documentazione e di integrazione.
- `06-Discussione.tex`: garanzie e compromessi di Rust nel caso di studio.
- `07-Conclusione.tex`: conclusioni, da scrivere.

Le didascalie, i rinvii a capitoli e sezioni e le citazioni utilizzano la numerazione di LaTeX. `elm-architecture.png` non è inclusa perché non richiamata nei testi.
