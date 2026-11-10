# Verifica delle fonti e delle citazioni della tesi

Data del controllo: 10 novembre 2026.

## Esito e perimetro

Sono stati esaminati tutti i 94 riferimenti presenti all'inizio del controllo e i 119 comandi di citazione nei capitoli 2-6. Il controllo comprende accessibilità della pagina, titolo, versione, localizzatori e corrispondenza con i passaggi citati. Per le descrizioni del Pomodoro Timer sono stati confrontati anche i sorgenti del progetto e le versioni risolte in `Cargo.lock`.

La bibliografia attuale contiene **82 voci, tutte richiamate**, e **114 comandi di citazione**. Questi conteggi includono la successiva semplificazione delle fonti Java, descritta sotto. I riferimenti Rust utilizzati nel testo sono conservati.

Al termine della prima correzione erano presenti **94 voci**, di cui **89 richiamate** e **5 non richiamate**, e **120 comandi di citazione**. In quella fase una duplicazione della specifica Java era stata unificata, era stata aggiunta una fonte Cargo più precisa ed era stato inserito un richiamo alla fonte `Display` già presente. Gli esiti della prima verifica sono conservati come documentazione storica.

Le fonti risultano pertinenti nel complesso. Cinque formulazioni meritano le precisazioni elencate sotto: non sono state riscritte nel testo della tesi. Non sono stati modificati prosa tecnica, esempi di codice, struttura dei capitoli o applicazione Rust.

### Limiti del controllo

- Le pagine ufficiali Rust, Cargo e del sito Ratatui non sono tutte versionate: il controllo fotografa il contenuto consultato in questa data. Java è riferito esplicitamente alla versione 21; Ratatui e Crossterm alle versioni del progetto.
- Alcune pagine docs.rs hanno restituito inizialmente un errore di recupero e sono state lette con un successivo accesso tramite i collegamenti ufficiali. Un errore dello strumento non è stato interpretato come prova di un URL inesistente.
- L'URL originale di `ratatui-test-backend` non è stato recuperabile. È stato verificato il tipo equivalente nella documentazione ufficiale di `ratatui-core 0.1.2`, versione effettivamente usata da Ratatui 0.30.2 secondo il lock del progetto, e aggiornato il riferimento. L'URL originale non viene dichiarato verificato.
- La correttezza dei listati applicativi è stata confrontata con i sorgenti. Questo controllo documentale non costituisce una dimostrazione della correttezza generale del programma.
- Autori e date non esplicitamente attestati non sono stati inventati. Il formato bibliografico `plain` è conservato.

## Correzioni applicate nella prima verifica

1. Spostati **116 gruppi di citazioni** prima della punteggiatura in LaTeX e i corrispondenti **116 gruppi** nei Markdown. In LaTeX è usata la forma `testo~\cite{chiave}.`; i richiami consecutivi sono mantenuti insieme prima del punto, con spazi non separabili.
2. Conservati listati, URL e definizioni delle note. Tutti i localizzatori precedenti sono mantenuti, salvo le due correzioni documentate nei punti successivi.
3. Unificata `java-method-invocation` nella voce `java-expressions`: entrambe indicavano il capitolo 15 della JLS Java 21. Il richiamo al dispatch nel §2.6 era stato portato a `\cite[sezione 15.12.4.4]{java-expressions}`; dopo la semplificazione usa la chiave `java-jls`. La nota Markdown conserva il collegamento diretto a quella sezione.
4. Per `CARGO_BIN_EXE_pomodoro-timer` nel §5.4.2 sostituito il rinvio alla sezione Integration tests di `targets` con `cargo-test`, sezione **Target Selection**. La [pagina ufficiale](https://doc.rust-lang.org/cargo/commands/cargo-test.html#target-selection) documenta direttamente la variabile, la costruzione del binario e l'uso di `env!`. Il testo tecnico è invariato.
5. Aggiornati URL e denominazione di `ratatui-test-backend` alla [documentazione di ratatui-core 0.1.2](https://docs.rs/ratatui-core/0.1.2/ratatui_core/backend/struct.TestBackend.html). Nessun aggiornamento della dipendenza.
6. Allineati i titoli delle pagine effettivamente consultate: **Methods**, **Performance in Loops vs. Iterators** e **Introduction to Garbage Collection Tuning**, sia in BibTeX sia nelle note Markdown.
7. Aggiunto il richiamo a `rust-display`, fonte già esistente, alla descrizione del contratto di `fmt` nel §6.2. Il [trait ufficiale](https://doc.rust-lang.org/std/fmt/trait.Display.html) documenta direttamente firma e formattazione destinata all'utente.
8. In questa prima fase erano state conservate le cinque voci non richiamate: `external-tools`, `workspaces`, `ratatui-backends`, `ratatui-counter-testing`, `rust-undefined-behavior`. Non comparivano nel PDF e sono state eliminate nella successiva semplificazione.

## Semplificazione delle fonti Java

- Eliminate le cinque voci inutilizzate elencate sopra e le due voci `java-string` e `java-null-pointer-exception`, dedicate a nozioni elementari.
- Accorpate `java-types`, `java-statements`, `java-classes`, `java-exceptions`, `java-interfaces` e `java-expressions` in `java-jls`: [The Java Language Specification, Java SE 21](https://docs.oracle.com/javase/specs/jls/se21/html/index.html). Le voci Java passano da 15 a 8.
- Rimossi soltanto sei richiami del capitolo 2: comportamento di `final`, dichiarazioni con `var`, `if` come istruzione, immutabilità di `String`, riferimenti nulli e `NullPointerException`, caratteristiche elementari delle interfacce. Rimosse anche le rispettive sei definizioni delle note Markdown, rimaste inutilizzate.
- Conservati tutti gli altri richiami Java. I dieci richiami alla JLS indicano le sezioni 4.2, 4.6, 8.9, 8.10, 9.7, 14.20.3, 15.12.4.4 e 15.27.2, oppure il capitolo 11 per le eccezioni; la sezione 8.10 è richiamata due volte. Le note Markdown mantengono i collegamenti diretti alle parti dell'opera.
- La bibliografia passa da 94 a 82 voci; le voci citate da 89 a 82 e i comandi di citazione da 120 a 114. Prosa, listati e riferimenti Rust citati sono invariati. Le osservazioni P1-P5 restano da valutare.

## Passaggi di contenuto da valutare

Queste osservazioni sono separate dalle correzioni bibliografiche, secondo la preferenza espressa. I collegamenti portano ai paragrafi interessati; la prosa della tesi è stata conservata.

### P1 - Generalizzazione sui linguaggi senza GC

Posizione: §2.1, [Markdown](../markdown/2.capitolo-2.md#L9), [LaTeX](Chapters/02-Rust.tex#L13).

Il riferimento `rust-ownership` presenta la gestione manuale come una delle alternative al GC, ma non sostiene l'affermazione quantitativa «nella maggior parte dei linguaggi senza GC». L'assenza di GC non implica necessariamente rilascio esplicito a ogni utilizzo: C++ offre RAII e smart pointer.

Proposta da valutare: «Nei linguaggi con gestione manuale della memoria, come C, è invece il programmatore a dover stabilire quando la memoria non serve più e a liberarla esplicitamente».

Riscontro: [Rust Book, ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html); [C++ Core Guidelines, R.1](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#r1-manage-resources-automatically-using-resource-handles-and-raii).

### P2 - Campi delle costanti enum Java

Posizione: §2.4, [Markdown](../markdown/2.capitolo-2.md#L84), [LaTeX](Chapters/02-Rust.tex#L97).

La frase «istanze di una stessa classe, che condividono quindi gli stessi campi» è troppo assoluta. La JLS §8.9.1 permette corpi specifici delle costanti, che dichiarano sottoclassi anonime con propri membri. Resta valida la differenza centrale rispetto alle varianti Rust che trasportano dati.

Proposta da valutare: «Gli enum di Java definiscono un insieme fisso di costanti del tipo enum. In Rust, invece, ogni variante può descrivere direttamente una diversa struttura di dati e rappresentare molti valori distinti».

Riscontro: [JLS Java 21, §8.9.1](https://docs.oracle.com/javase/specs/jls/se21/html/jls-8.html#jls-8.9.1).

### P3 - Modifica di una lista durante l'iterazione

Posizione: §2.3, [Markdown](../markdown/2.capitolo-2.md#L52), [LaTeX](Chapters/02-Rust.tex#L62).

Il riferimento `java-cme` è corretto e la tesi menziona già il criterio best-effort. La frase può però far pensare che qualsiasi modifica a qualsiasi lista provochi l'eccezione. La documentazione si riferisce a modifiche non permesse e a iteratori fail-fast: modifiche consentite dall'iteratore e implementazioni concorrenti hanno contratti diversi.

Proposta da valutare: «In Java, una modifica strutturale diretta di una lista durante l'uso di un iteratore fail-fast può essere rilevata durante l'esecuzione con una ConcurrentModificationException; il rilevamento avviene secondo un criterio best-effort».

Il paragone riguarda invalidazione dell'iterazione e disciplina degli accessi: in Java non descrive lo stesso rischio di accesso a memoria liberata dell'esempio Rust.

Riscontro: [Java 21, ConcurrentModificationException](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ConcurrentModificationException.html).

### P4 - Dispatch dinamico e valore restituito da source

Posizione: §6.2, [Markdown](../markdown/6.capitolo-6.md#L36), [LaTeX](Chapters/06-Discussione.tex#L46).

Il riferimento `rust-trait-objects` sostiene il dispatch dinamico delle chiamate attraverso trait object. Il semplice fatto che `source` restituisca `&dyn Error` non rende necessariamente dinamica la chiamata a `source` stessa: questa può avvenire su un tipo concreto. Il trait object è un valore attraverso il quale si possono invocare metodi con dispatch dinamico.

Proposta da valutare: «Il riferimento al trait object restituito da source consente invece di invocare i metodi dell'errore tramite dispatch dinamico, in base al suo tipo concreto».

Riscontro: [Rust Book, Performing Dynamic Dispatch](https://doc.rust-lang.org/book/ch18-02-trait-objects.html#performing-dynamic-dispatch).

### P5 - clone e duplicazione dei dati nello heap

Posizione: §§2.1 e 2.3, [Markdown](../markdown/2.capitolo-2.md#L39), [LaTeX](Chapters/02-Rust.tex#L47).

La spiegazione è corretta per la `String` dell'esempio: `clone` duplica anche il buffer. Come affermazione generale su tutti i tipi, però, potrebbe essere letta come promessa di copia profonda. Per esempio `Rc::clone` duplica il puntatore conteggiato e condivide la stessa allocazione.

Proposta da valutare: circoscrivere «per duplicare anche i dati nello heap» al caso di `String`, oppure precisare che il comportamento di `clone` dipende dal tipo.

Riscontro: [Rust Book, ownership e clone di String](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#variables-and-data-interacting-with-clone); [libreria standard, Rc](https://doc.rust-lang.org/std/rc/).

## Verifica per fonte

Sono riportate tutte le **94 chiavi originali**, comprese quelle poi eliminate o accorpate, più le nuove chiavi `cargo-test` e `java-jls`: **96 schede di controllo** e **82 voci attuali**. Il collegamento di ciascuna chiave porta alla fonte consultata o al riferimento sostitutivo verificato. Nei richiami, un numero tra parentesi indica più occorrenze nella medesima sezione. Le righe delle voci eliminate o accorpate conservano il riscontro dell'audit e ne indicano lo stato attuale.

«Verificata» indica che la fonte è accessibile e sostiene gli usi riportati; «Fonte verificata; Pn» distingue la validità della fonte dalla formulazione della tesi da precisare. Per le fonti non citate è stata controllata la pagina e la sua identità, senza attribuirle affermazioni del testo.

| Chiave e fonte | Richiami attuali o destinazione | Esito | Controllo |
| --- | --- | --- | --- |
| [`ratatui-reexport`](https://docs.rs/ratatui/0.30.2/ratatui/index.html) | §3.3 | Verificata | Feature predefinita crossterm e re-export verificati nella documentazione 0.30.2; coincide con Cargo.lock. |
| [`cargo`](https://doc.rust-lang.org/cargo/index.html) | §3.2 | Verificata | Gestione dei pacchetti, dipendenze, compilazione e registro crates.io coerenti con l'introduzione e l'indice ufficiale dei comandi. |
| [`layout`](https://doc.rust-lang.org/cargo/guide/project-layout.html) | §3.2 | Verificata | Confermate le convenzioni Cargo.toml, Cargo.lock, src/lib.rs, src/main.rs e tests/. |
| [`targets`](https://doc.rust-lang.org/cargo/reference/cargo-targets.html) | §5; §3.2; §3.2.1 (2); §5.1 | Verificata | Confermati libreria unica, target binari, API pubblica e crate separati per i test; il richiamo specifico a CARGO_BIN_EXE è stato sostituito con cargo-test. |
| [`lock`](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html) | §3.2 | Verificata | Il manifest descrive requisiti; il lock registra dipendenze risolte e ne favorisce la riproducibilità. La formulazione prudente della tesi è corretta. |
| [`cargo-features`](https://doc.rust-lang.org/cargo/reference/features.html) | §3.3 | Verificata | Confermati feature flag e dipendenze opzionali selezionate in compilazione. |
| [`crates`](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html) | §3.2.1 | Verificata | Confermate forme binary/library, unità di compilazione e crate root. |
| [`tests`](https://doc.rust-lang.org/book/ch11-03-test-organization.html) | §3.2.1; §4.2; §5.1 (2) | Verificata | Confermati cfg(test), accesso agli elementi privati dai sottomoduli e API pubblica nei test esterni. |
| [`modules`](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) | §3.2.2 (4) | Verificata | Confermati crate root, dichiarazioni mod, sottomoduli, use e separazione tra gerarchia logica e file. |
| [`module-files`](https://doc.rust-lang.org/reference/items/modules.html) | §3.2.2 (2) | Verificata | Confermate le regole per moduli in file separati e percorsi dei sottomoduli. |
| [`cargo-modules`](https://github.com/regexident/cargo-modules) | §3.2.2 | Verificata | README del repository ufficiale: comando structure e opzioni --no-fns, --no-traits, --no-types presenti. |
| [`external-tools`](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands) | Nessuno | Eliminata: non citata | Pagina e sezione Custom subcommands accessibili; fonte non richiamata nel testo attuale. |
| [`visibility`](https://doc.rust-lang.org/reference/visibility-and-privacy.html) | §2.1; §3.2.2 (2); §4.2 (2) | Verificata | Confermati privato predefinito, accesso dai discendenti, catena dei moduli pubblici e riesportazioni. Il testo considera i casi del progetto. |
| [`workspaces`](https://doc.rust-lang.org/cargo/reference/workspaces.html) | Nessuno | Eliminata: non citata | Pagina accessibile; condivisione di lock e directory di output documentata. Fonte non richiamata. |
| [`ratatui-backend-trait`](https://docs.rs/ratatui/0.30.2/ratatui/backend/trait.Backend.html) | §3.3 (2) | Verificata | Documentazione 0.30.2 letta dopo un primo errore di recupero; confermati disegno, cursore, dimensioni e assenza di lettura eventi dal trait. |
| [`ratatui-terminal`](https://docs.rs/ratatui/0.30.2/ratatui/struct.Terminal.html) | §3.3 | Verificata | Documentazione 0.30.2: Terminal<B>, rendering in Frame e doppio buffer confermati; primo recupero fallito, successivo riuscito. |
| [`ratatui-backends`](https://ratatui.rs/concepts/backends/) | Nessuno | Eliminata: non citata | Pagina Backends accessibile; fonte non richiamata. |
| [`ratatui-event-handling`](https://ratatui.rs/concepts/event-handling/) | §3.3 (2); §4.3.1 | Verificata | Overview e Centralized catching, message passing sostengono separazione della lettura eventi e inoltro tramite chiamate o messaggi. |
| [`ratatui-raw-mode`](https://ratatui.rs/concepts/backends/raw-mode/) | §3.3 | Verificata | Confermate disattivazione di eco e line buffering e gestione esplicita di Ctrl+C. |
| [`ratatui-alternate-screen`](https://ratatui.rs/concepts/backends/alternate-screen/) | §3.3 | Verificata | Confermata separazione dalla schermata principale e ripristino del contenuto della shell. |
| [`ratatui-run`](https://docs.rs/ratatui/0.30.2/ratatui/fn.run.html) | §3.3 | Verificata | Firma e descrizione 0.30.2 confermano init, callback con &mut DefaultTerminal e restore al ritorno, anche se R è un Result di errore. |
| [`ratatui-init`](https://docs.rs/ratatui/0.30.2/ratatui/fn.init.html) | §3.3 | Verificata | Confermati Stdout, CrosstermBackend, raw mode, alternate screen e panic hook; verificato anche il sorgente locale 0.30.2. |
| [`ratatui-restore`](https://docs.rs/ratatui/0.30.2/ratatui/fn.restore.html) | §3.3 | Verificata | Confermati tentativo di disabilitare raw mode e uscire dall'alternate screen; gli eventuali errori di ripristino sono stampati e ignorati. |
| [`rust-enums`](https://doc.rust-lang.org/reference/items/enumerations.html#discriminants) | §4.1 | Verificata | Confermato discriminante logico; la rappresentazione Rust può usare meno bit o altri mezzi per distinguere le varianti. |
| [`rust-layout`](https://doc.rust-lang.org/reference/type-layout.html) | §4.1 | Verificata | Confermate assenza di ordine fisico garantito per i campi, allineamento e padding; i diagrammi sono dichiarati concettuali. |
| [`rust-match`](https://doc.rust-lang.org/book/ch06-02-match.html) | §2.4 | Verificata | Confermati estrazione dei dati, esaustività e pattern generico che copre i casi restanti. |
| [`rust-option`](https://doc.rust-lang.org/std/option/) | §2.5 | Verificata | Confermati Some/None, assenza esplicita e necessità di scegliere un'operazione di estrazione; and_then/unwrap_or coerenti col ciclo. |
| [`rust-borrowing`](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) | §2.3 (2) | Verificata | Confermati prestiti condivisi/esclusivi, validità dei riferimenti e prevenzione delle data race nel modello safe. |
| [`crossterm-key-kind`](https://docs.rs/crossterm/0.29.0/crossterm/event/enum.KeyEventKind.html) | §4.2 | Verificata | Versione 0.29.0: varianti Press, Repeat e Release presenti; la selezione dei soli Press corrisponde a input.rs. |
| [`elm-architecture`](https://guide.elm-lang.org/architecture/) | §4.3 | Verificata | Confermati ruoli Model, Update e View; l'immutabilità è approfondita dalla fonte ratatui-tea. |
| [`ratatui-tea`](https://ratatui.rs/concepts/application-patterns/the-elm-architecture/) | §4.3 | Verificata | La pagina presenta sia l'aggiornamento immutabile sia l'alternativa con &mut Model; il confronto della tesi è coerente. |
| [`crossterm-poll`](https://docs.rs/crossterm/0.29.0/crossterm/event/fn.poll.html) | §4.3.1 | Verificata | Versione 0.29.0: timeout massimo, Ok(true)/Ok(false) e garanzia della successiva read non bloccante confermati. |
| [`rust-instant`](https://doc.rust-lang.org/std/time/struct.Instant.html) | §4.3.2 | Verificata | Confermati misura monotona e duration_since. La precondizione sugli istanti è esplicitamente una scelta di update. |
| [`rust-duration`](https://doc.rust-lang.org/std/time/struct.Duration.html#method.saturating_sub) | §4.3.2 | Verificata | saturating_sub restituisce Duration::ZERO se il risultato sarebbe negativo; coerente con il listato. |
| [`ratatui-rendering`](https://ratatui.rs/concepts/rendering/) | §4.3.3 | Verificata | Confermati immediate mode, ricostruzione a ogni frame e responsabilità dell'applicazione nel richiedere il disegno. |
| [`ratatui-frame`](https://docs.rs/ratatui/0.30.2/ratatui/struct.Frame.html) | §4.3.3 | Verificata | Versione 0.30.2: render_widget scrive nel buffer del Frame; aggiornamenti al backend successivi alla callback. |
| [`ratatui-buffer`](https://docs.rs/ratatui/0.30.2/ratatui/buffer/struct.Buffer.html) | §4.3.3; §5.2.3 | Verificata | Versione 0.30.2: griglia di Cell, simboli/stili ed Eq/PartialEq confermati; il confronto dei buffer nei test è appropriato. |
| [`ratatui-rendering-internals`](https://ratatui.rs/concepts/rendering/under-the-hood/) | §4.3.3 | Verificata | Confermati doppio buffer, diff e aggiornamento delle sole celle cambiate; distinto dall'alternate screen. |
| [`ratatui-test-backend`](https://docs.rs/ratatui-core/0.1.2/ratatui_core/backend/struct.TestBackend.html) | §5.2.3 | Riferimento sostituito | URL originale non recuperabile; sostituito con TestBackend di ratatui-core 0.1.2, versione effettiva nel lock e tipo riesportato da Ratatui 0.30.2. |
| [`rust-undefined-behavior`](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) | Nessuno | Eliminata: non citata | Pagina accessibile; distingue unsafe da comportamento indefinito. Fonte non richiamata. |
| [`rust-writing-tests`](https://doc.rust-lang.org/book/ch11-01-writing-tests.html) | §5; §5.1 | Verificata | Confermati attributo test, assert/assert_eq e panic come criterio di fallimento dei test illustrati. |
| [`rustdoc-documentation-tests`](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) | §5; §5.3 | Verificata | Confermati estrazione, compilazione ed esecuzione degli esempi nei commenti; ruolo degli esempi documentali coerente. |
| [`ratatui-counter-testing`](https://ratatui.rs/tutorials/counter-app/basic-app/#testing-the-ui-output) | Nessuno | Eliminata: non citata | Pagina e sezione Testing the UI Output accessibili; fonte non richiamata. |
| [`rust-command`](https://doc.rust-lang.org/std/process/struct.Command.html) | §5.4.2 | Verificata | Confermati current_dir del figlio, configurazione stdin e output che attende e raccoglie stdout/stderr e stato. |
| [`rust-result`](https://doc.rust-lang.org/std/result/) | §2.5; §6.1 | Verificata | Confermati Ok/Err e must_use come warning, non obbligo di recupero; coerenti i limiti discussi nel capitolo 6. |
| [`rust-null`](https://doc.rust-lang.org/std/ptr/fn.null.html) | §2.5 | Verificata | Confermata costruzione di puntatori grezzi nulli; la condizione unsafe per dereferenziarli è sostenuta anche da rust-unsafe. |
| [`rust-recoverable-errors`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) | §2.5 | Verificata | Confermati propagazione con ?, ritorno anticipato di Err e conversione attraverso From. |
| [`rust-ownership`](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) | §2.1 (3); §2.3 (4) | Fonte verificata; P1, P5 | Move, Copy, clone di String e rilascio automatico confermati. Restano le precisazioni P1 e P5 sulla generalizzazione a tutti i linguaggi/tipi. |
| [`rust-lifetimes`](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) | §2.3 | Verificata | Confermati relazioni tra prestiti, annotazioni che non prolungano i valori e riferimenti statici. |
| [`rust-lifetime-elision`](https://doc.rust-lang.org/reference/lifetime-elision.html) | §2.3; §6.2 | Verificata | Confermate elisione con singolo input e regola di &self per il riferimento restituito da source. |
| [`rust-traits`](https://doc.rust-lang.org/book/ch10-02-traits.html) | §2.6 (3) | Verificata | Confermati metodi richiesti/predefiniti, impl separato dalla definizione e vincoli generici. |
| [`rust-closures`](https://doc.rust-lang.org/reference/types/closure.html) | §2.7 (2) | Verificata | Confermati Capture modes e Call traits and coercions, gerarchia Fn/FnMut/FnOnce e distinzione tra cattura e uso dei valori. |
| [`rust-display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) | §6.2 | Verificata | Pagina accessibile: fmt e formattazione per l'utente; fonte prima non richiamata, ora collegata esplicitamente alla spiegazione di Display nel §6.2. |
| [`java-element-visitor`](https://docs.oracle.com/en/java/javase/21/docs/api/java.compiler/javax/lang/model/element/ElementVisitor.html) | §6.3 | Verificata | API Java 21: accept invoca visitXyz appropriato; documentato anche il costo di nuove operazioni sui visitor. |
| [`java-sealed`](https://docs.oracle.com/en/java/javase/21/language/sealed-classes-and-interfaces.html) | §2.4 | Verificata | Confermata restrizione dei sottotipi tramite sealed/permits nella documentazione Java 21. |
| [`java-pattern-switch`](https://docs.oracle.com/en/java/javase/21/language/pattern-matching-switch.html) | §2.4; §6.3 | Verificata | Confermati pattern su tipi riferimento e controllo di esaustività, inclusi i sottotipi sealed. |
| [`java-null-pointer-exception`](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/NullPointerException.html) | Nessuno | Eliminata: nozione elementare | API Java 21: chiamare un metodo di istanza tramite null causa NullPointerException. |
| [`java-interfaces`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-9.html) | Confluita in `java-jls` | Accorpata | JLS 9: interfacce, metodi default e annotazioni; §9.7 sostiene letteralmente l'assenza di effetti runtime intrinseci delle annotazioni. Richiamo elementare del capitolo 2.6 rimosso; conservato quello alla sezione 9.7. |
| [`rust-implementations`](https://doc.rust-lang.org/reference/items/implementations.html) | §6.2 | Verificata | Confermate coherence, orphan rules e non sovrapposizione; la tesi limita esplicitamente la semplificazione ai casi trattati. |
| [`rust-interior-mutability`](https://doc.rust-lang.org/reference/interior-mutability.html) | §2.3 | Verificata | Confermati modifica tramite riferimento condiviso e controlli runtime di RefCell; non tutti i meccanismi usano gli stessi controlli. |
| [`rust-error`](https://doc.rust-lang.org/std/error/trait.Error.html) | §6.2 | Verificata | Confermati supertrait Debug+Display e firma source con dyn Error + 'static; il codice coincide con config.rs. |
| [`rust-trait-objects`](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) | §2.6; §6.2 | Fonte verificata; P4 | Confermata la distinzione dispatch statico/dinamico; P4 precisa che sono le chiamate attraverso il trait object a essere dinamiche. |
| [`java-method-invocation`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-15.html#jls-15.12.4.4) | Confluita in `java-jls` | Accorpata nella prima verifica e nella semplificazione | §15.12.4.4 accessibile e pertinente; voce prima unificata in java-expressions e ora in java-jls, conservando il localizzatore nel richiamo. |
| [`java-language-changes`](https://docs.oracle.com/en/java/javase/21/language/java-language-changes-summary.html) | §6.3 | Verificata | Confermate stabilizzazione di sealed in Java 17 e del pattern matching per switch in Java 21. |
| [`rust-introduction`](https://doc.rust-lang.org/book/ch00-00-introduction.html) | §2.1 | Verificata | Il testo introduttivo sostiene esplicitamente controllo di basso livello, affidabilità ed errori di concorrenza rilevati dal compilatore. |
| [`java-gc`](https://docs.oracle.com/en/java/javase/21/gctuning/introduction-garbage-collection-tuning.html) | §2.1 | Verificata | Confermate gestione automatica della memoria, overhead e compromessi dei collector; titolo aggiornato a quello della pagina. |
| [`rust-iterators-performance`](https://doc.rust-lang.org/book/ch13-04-performance.html) | §2.1; §2.7 | Verificata | Confermate prestazioni comparabili e astrazioni a costo zero; titolo attuale Performance in Loops vs. Iterators aggiornato. |
| [`rust-unsafe`](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) | §2.1 | Verificata | Confermati limiti conservativi dell'analisi statica e operazioni unsafe, inclusa la dereferenziazione di puntatori grezzi. |
| [`rust-variables`](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html) | §2.1; §2.2 (2) | Verificata | Confermati immutabilità predefinita, mut e shadowing; la mutabilità interna è trattata separatamente. |
| [`java-types`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-4.html) | Confluita in `java-jls` | Accorpata | JLS 4.2, 4.6 e 4.12.4 confermano interi/char, cancellazione del primo vincolo e distinzione tra final e immutabilità dell'oggetto. Richiamo a final rimosso; conservati quelli alle sezioni 4.2 e 4.6. |
| [`rust-data-types`](https://doc.rust-lang.org/book/ch03-02-data-types.html) | §2.2 (2) | Verificata | Confermati inferenza dei tipi e interi primitivi con e senza segno. |
| [`rust-functions`](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) | §2.2 (2) | Verificata | Confermati parametri tipizzati, espressione finale, punto e virgola, unità e return anticipato. |
| [`java-statements`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-14.html) | Confluita in `java-jls` | Accorpata | JLS 14.4, 14.9 e 14.20.3 confermano var, if come istruzione e chiusura delle risorse AutoCloseable. Richiami a var e if rimossi; conservato quello alla sezione 14.20.3. |
| [`rust-drop`](https://doc.rust-lang.org/book/ch15-03-drop.html) | §2.3 | Verificata | Confermati rilascio di file/connessioni/lock e codice di pulizia inserito automaticamente. |
| [`rust-vectors`](https://doc.rust-lang.org/book/ch08-01-vectors.html) | §2.3 (2) | Verificata | L'esempio con push e riferimento al primo elemento coincide con quello che motiva E0502 e la possibile riallocazione. |
| [`java-cme`](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ConcurrentModificationException.html) | §2.3 | Fonte verificata; P3 | La fonte parla di modifiche non permesse e iteratori fail-fast, senza garanzia assoluta; vedere P3 per precisare il confronto. |
| [`rust-slices`](https://doc.rust-lang.org/book/ch04-03-slices.html) | §2.3 | Verificata | Confermati &[T], &str, slice di String/array e stringhe letterali nel binario. |
| [`java-string`](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/String.html) | Nessuno | Eliminata: nozione elementare | API Java 21: String rappresenta testo e i suoi oggetti sono immutabili. |
| [`rust-reference-cycles`](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) | §2.3 | Verificata | Confermati cicli con Rc/RefCell, mancato rilascio e memory leak compatibili con memory safety. |
| [`rust-methods`](https://doc.rust-lang.org/book/ch05-03-method-syntax.html) | §2.4 | Verificata | Confermati impl, receiver self/&self/&mut self e funzioni associate usate come costruttori; titolo aggiornato a Methods. |
| [`rust-oop`](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html) | §2.4 | Verificata | Confermata assenza di ereditarietà tra struct e ruolo dei trait per riuso/polimorfismo. |
| [`java-classes`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-8.html) | Confluita in `java-jls` | Accorpata; P2 | JLS 8.10 conferma record e metodi generati; §8.9.1 richiede la precisazione P2 sulle classi specifiche delle costanti enum. |
| [`rust-if-let`](https://doc.rust-lang.org/book/ch06-03-if-let.html) | §2.4 | Verificata | Confermati if let e let...else per trattare un solo pattern senza match completo. |
| [`java-exceptions`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-11.html) | Confluita in `java-jls` | Accorpata | JLS 11 conferma checked/unchecked, RuntimeException/Error e obblighi di dichiarazione o gestione. |
| [`rust-panic`](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html) | §2.5 | Verificata | Confermati unwind predefinito e possibilità di abort; il testo dichiara il comportamento predefinito. |
| [`rust-derive`](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html) | §2.6 | Verificata | Confermati Debug, Clone, Copy e PartialEq derivabili e generazione tramite derive. |
| [`rust-generics`](https://doc.rust-lang.org/book/ch10-01-syntax.html) | §2.6 | Verificata | Sezione Performance of Code Using Generics: monomorfizzazione e assenza del costo del dispatch dinamico nei generici concreti. |
| [`java-expressions`](https://docs.oracle.com/javase/specs/jls/se21/html/jls-15.html) | Confluita in `java-jls` | Accorpata | JLS 15.27.2 per le lambda e §15.12.4.4 per il dispatch; assorbe la voce duplicata java-method-invocation. |
| [`rust-iterators`](https://doc.rust-lang.org/book/ch13-02-iterators.html) | §2.7 | Verificata | Confermati pigrizia, map/filter, consumo e closure passate agli adattatori. |
| [`rust-macros`](https://doc.rust-lang.org/book/ch20-05-macros.html) | §2.8 | Verificata | Confermate macro dichiarative/procedurali, derive e argomenti variabili per println. |
| [`rust-fmt`](https://doc.rust-lang.org/std/fmt/) | §2.8 | Verificata | Confermato controllo della stringa di formato in compilazione e errore per argomenti inutilizzati. |
| [`java-formatter`](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Formatter.html) | §2.8 | Verificata | API Java 21: argomenti aggiuntivi ignorati, mancanti segnalati con MissingFormatArgumentException. |
| [`rust-attributes`](https://doc.rust-lang.org/reference/attributes.html) | §2.8 | Verificata | Confermati attributi esterni, metadati e trattamento da parte del compilatore. |
| [`rust-panic-macro`](https://doc.rust-lang.org/std/macro.panic.html) | §2.5 | Verificata | Confermati panic del thread corrente, hook predefinito e distinzione tra Result e panic. |
| [`cargo-test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html#target-selection) | §5.4.2 | Verificata | Nuova fonte: Target Selection documenta esplicitamente CARGO_BIN_EXE_<name> e l'uso di env! nei test di integrazione. |
| [`java-jls`](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) | §2.2; §2.3; §2.4 (2); §2.5; §2.6 (3); §2.7; §2.8 | Fonte verificata; P2 | Opera unificata della JLS Java 21: dieci richiami con localizzatori precisi; assorbe le sei voci di capitolo precedenti. Le note Markdown conservano i collegamenti diretti alle sezioni; resta da valutare P2 sugli enum. |

## Validazione tecnica della prima correzione

- Nessuna citazione bibliografica residua dopo il punto nei sorgenti LaTeX e nel corpo dei Markdown.
- Nessuna chiave BibTeX mancante o duplicata; nessun documento duplicato soltanto per la presenza di un frammento URL.
- Nessuna nota Markdown richiamata ma priva di definizione; tutti gli URL delle note corrispondono a documenti presenti nella bibliografia.
- Nessuna etichetta LaTeX mancante o duplicata.
- Confrontati i 119 comandi di citazione originali con i 120 finali: nessuna fonte o indicazione di sezione è stata persa, tenendo conto delle sostituzioni documentate e del richiamo aggiunto a `Display`.
- Tutti gli 89 URL bibliografici incorporati nel PDF corrispondono alle rispettive voci effettivamente richiamate.
- Il confronto con la copia precedente alla correzione conferma che, rimuovendo richiami e spaziatura di impaginazione, la prosa è identica; i blocchi di codice sono identici.
- Conservate le modifiche dell'autore già presenti all'inizio del lavoro. Non sono stati modificati file Rust o Cargo.
- `git diff --check` completato senza errori di spaziatura.

### Compilazione e controllo del PDF prima della semplificazione

La compilazione con `latexmk -pdf -interaction=nonstopmode -halt-on-error Thesis.tex`, eseguita da `ThesisGuide/`, è terminata con codice 0. Il PDF aggiornato contiene **67 pagine** e **89 voci bibliografiche**, numerate automaticamente da BibTeX con lo stile `plain`.

Il log finale non contiene errori, citazioni o riferimenti indefiniti, né avvisi `Overfull`. Restano quattro avvisi `Underfull \hbox`: uno nell'elenco delle figure e tre nei paragrafi del capitolo sul testing (righe 89-90 e 327-328 del sorgente). Restano inoltre avvisi relativi ai pacchetti del modello LaTeX. Non impediscono la compilazione; nei punti interessati non sono stati osservati tagli o sovrapposizioni.

Tutte le 67 pagine sono state renderizzate con Poppler e controllate in tavole di anteprima. Sono state inoltre ispezionate a maggiore risoluzione le pagine PDF 9, 12, 16, 52 e 54, insieme a tutte le pagine della bibliografia (61-67), verificando richiami, indicazioni di sezione, collegamenti e rientri. Non sono stati rilevati elementi tagliati, sovrapposizioni o caratteri illeggibili. Il controllo delle coordinate del testo non rileva blocchi fuori pagina.

La ricerca dei richiami dopo il punto nel testo estratto dal PDF, escludendo la bibliografia, non restituisce occorrenze. Il punto esclamativo della macro `env!` è stato distinto dalla punteggiatura di fine frase. Introduzione e conclusioni, attualmente presenti come capitoli senza testo, sono state conservate nello stato del progetto.

## Validazione della semplificazione

- Confermate **82 chiavi BibTeX distinte, tutte citate**, **114 comandi di citazione** e **10 richiami a `java-jls`**, tutti con un localizzatore. Nessuna chiave mancante, duplicata o inutilizzata e nessun documento duplicato per frammenti URL.
- Confrontati i 120 comandi precedenti con i 114 attuali: le sole differenze sono le sei rimozioni concordate, l'accorpamento delle chiavi JLS e l'aggiunta del localizzatore «capitolo 11» per le eccezioni.
- Nessuna nota Markdown priva di definizione, inutilizzata o duplicata. Le note JLS conservano i collegamenti diretti ai capitoli e alle sezioni dell'opera rappresentata da `java-jls` in bibliografia.
- Nessun richiamo dopo il punto nei sorgenti o nel testo estratto dal PDF, escludendo la bibliografia. Gli **82 URL bibliografici del PDF** corrispondono esattamente alle 82 voci citate.
- Il confronto con la copia precedente alla semplificazione conferma prosa e listati invariati; i metadati delle fonti rimaste separate sono identici. Sono cambiati soltanto bibliografia, capitolo 2 in LaTeX e Markdown, e questo rapporto. Conservato anche il contenuto già presente nell'indice Git.
- `git diff --check` completato senza errori.

La compilazione con `latexmk -pdf -interaction=nonstopmode -halt-on-error Thesis.tex` è terminata con codice 0. Il PDF attuale contiene **67 pagine e 82 voci bibliografiche**. BibTeX ha aggiornato automaticamente la numerazione con lo stile `plain`. Il log finale non contiene errori, riferimenti o citazioni indefiniti, né avvisi `Overfull`; restano i quattro avvisi `Underfull` e gli avvisi dei pacchetti già descritti nella prima verifica.

Tutte le 67 pagine sono state renderizzate con Poppler e ispezionate in tavole di anteprima; sono state controllate a maggiore risoluzione le pagine PDF 10, 13, 15-18 e tutte le pagine bibliografiche, dalla 61 alla 67. Non sono stati osservati tagli, sovrapposizioni o caratteri illeggibili; il controllo delle coordinate non rileva blocchi di testo fuori pagina. La bibliografia mantiene l'impaginazione del modello e l'ultima pagina contiene una sola voce.

