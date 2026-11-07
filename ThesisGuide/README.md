# Tesi di Lorenzo Yang

Il documento usa il template del Corso di Laurea in Informatica dell'Università degli Studi di Firenze. I capitoli 2 e 3 sono convertiti dai Markdown originali; i capitoli 1, 4, 5 e 6 contengono soltanto il titolo e un'etichetta per i riferimenti.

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
- `Chapters/`: un file per capitolo, con numerazione automatica. Per completare i capitoli ancora vuoti, scrivere dopo la rispettiva etichetta.
- `Typesetting.tex`: colorazione Rust in `\setminted[rust]` (tema `default`), stile dei listati Bash e testo, caratteri degli alberi delle directory e macro `\code{...}` per il codice nel testo. Definisce anche l'ambiente `listatobreve`, da usare attorno ai listati brevi che non devono dividersi tra due pagine; i listati lunghi restano semplici ambienti `minted` e possono proseguire nella pagina successiva.
- `Figures/`: copie delle cinque immagini usate nei Markdown e sorgenti TikZ dei quattro diagrammi.
- `Bibliography.bib`: 36 fonti, deduplicate per documento, richiamate con `\cite{chiave}`. Le precisazioni su sezioni e metodi restano nei richiami. I campi `key` servono all'ordinamento delle fonti senza autore; non attribuiscono la paternità delle pagine.
- `FrontMatter/TitlePage.tex`, `classicthesis.sty` e `logo/`: frontespizio, stile e logo del template universitario.

I file in `../../markdown/` e il progetto Rust non sono modificati. La conversione non è una sincronizzazione automatica: eventuali modifiche successive ai Markdown devono essere riportate anche nei sorgenti LaTeX.

## Contenuti convertiti

Sono inclusi integralmente i due capitoli, con 21 blocchi di codice/testo, tre tabelle, cinque immagini e quattro diagrammi vettoriali. Le didascalie, i rinvii a capitoli/sezioni e le citazioni utilizzano la numerazione di LaTeX. `elm-architecture.png` non è inclusa perché non richiamata nei testi originali.
