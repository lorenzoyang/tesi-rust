# Domande della commissione e risposte

**Progettazione, sviluppo e testing in Rust: un caso di studio**

- **Da studiare stasera:** il gruppo A (dodici domande)
- **Da leggere una volta:** i gruppi B, C, D, E. Le domande con ★ sono le più probabili.
- **Da completare con la tua esperienza:** il gruppo F
- **Durata di una risposta:** da 20 a 40 secondi

## 1. Come funzionano le domande

**Che cosa dice il regolamento** ([Prova finale, classe L-31](https://www.informatica.unifi.it/vp-114-regolamento-prova-finale-classe-l31.html)):

- La prova finale è la presentazione orale della tesi davanti alla Commissione, formata da almeno tre membri.
- A ogni tesi è assegnato un Lettore, che approfondisce la tesi per aiutare la Commissione a valutarla.
- Se il Lettore o il Relatore non fa parte della Commissione, manda un giudizio scritto al Presidente almeno tre giorni prima.

**Che cosa non dice:** chi fa le domande, quante sono, quanto durano, e se il giudizio del Lettore viene letto in aula. Che di solito arriva una sola domanda, spesso semplice, è una consuetudine e non una regola.

| Chi può fare la domanda | Che cosa conosce | Che cosa chiede di solito | Gruppi |
|---|---|---|---|
| Il relatore (il più probabile, se manca il Lettore) | Tutta la tesi | Una domanda che ti fa mostrare il lavoro: Java, test, confine | A1–A6, A10, A11, C, D |
| Il presidente o un altro membro | Solo la presentazione | Una curiosità su una slide, oppure su Rust in generale | A7–A9, A12, B, E, F |
| Il Lettore, attraverso il giudizio scritto | La tesi letta per intero | Un'osservazione su parti non presentate: trait, tipi algebrici, moduli | B1, B8, C4, C10, C12 |

## 2. Come rispondere

1. La **prima frase** risponde subito: sì, no, oppure l'idea principale.
2. Poi **un esempio** dal timer.
3. Poi **fermati**. Non serve aggiungere altro.

| Situazione | Che cosa dire |
|---|---|
| Non hai capito la domanda | «Mi scusi, può ripetere la domanda?» |
| La domanda può avere due significati | «Intende … oppure …?» |
| Ti serve un momento per pensare | «Rispondo con un esempio del mio progetto.» |
| Non conosci la risposta | «Nella tesi non l'ho approfondito. Posso dire però che …» |
| Ti fanno un'obiezione corretta | «Sì, è vero. Nella presentazione ho semplificato. …» |

**La frase che serve quasi sempre:** «Ciò che è scritto nei tipi lo verifica il compilatore. Il resto lo verificano i test, nei casi che ho scritto.»

## 3. Se senti questa parola

| Parola nella domanda | Vai a | Idea della risposta |
|---|---|---|
| errore, «se compila funziona?» | A1 | somma al posto della sottrazione |
| intervallo, centottanta, zero minuti | A2 | Config ha campi privati e controlla |
| meno test, servono ancora | A3 | alcuni non servono, la logica resta |
| Optional, null | A4 | in Java null esiste ancora |
| eccezioni, throws, checked | A5 | Result è un valore restituito |
| sealed, record, switch | A6 | è vero, anche Java 21 |
| push, vettore, correggere | A7 | usare primo prima, oppure copiare |
| costo, runtime, controlli | A8 | restano indice e RefCell |
| C++, smart pointer | A9 | stessa idea, ma controlla il compilatore |
| mock, Mockito, iniezione | A10 | tre operazioni come parametri |
| copertura, mutation | A11 | non misurata, è uno sviluppo futuro |
| thread, concorrenza, data race | A12 | thread per gli eventi, canale |
| trait, interfacce | B1 | implementazione separata dal tipo |
| intero, copia, clone | B2, B3 | gli interi si copiano |
| memory leak, cicli | B5 | no, i leak sono possibili |
| MVC, Observer, State, Visitor | C9, C10 | un enum e un match |
| righe di codice, dimensioni | C19 | circa seicento, più ottocento di test |
| svantaggi, difficoltà | E2, F2 | esplicitezza |
| prestazioni, velocità | E3 | non era la domanda della tesi |
| dove si usa Rust | E6 | kernel Linux, Android |

## A. Da studiare stasera

### A1. Può fare un esempio di errore che il compilatore non vede, ma i test sì?

*Tesi: 5.2.2 e 6.4 · slide 11 · l'esempio della somma è fuori dalla tesi, verificato su una copia del progetto*

**Può essere chiesta così:** «Se il programma compila, è corretto?» · «A che cosa servono i test, se il compilatore controlla già tanto?»

Sì. Prendo la funzione che aggiorna il tempo. Se scrivo una somma al posto della sottrazione, il programma compila, perché i tipi sono giusti. Però il tempo residuo cresce invece di diminuire. I test di update falliscono subito: dopo dieci minuti si aspettano quindici minuti residui. Un altro esempio: se associo il tasto r al comando sbagliato, il programma compila, ma il test dei comandi fallisce.

**Se chiede il contrario, un errore che vede il compilatore:** Quando il timer riprende, creo di nuovo lo stato in esecuzione. Se dimentico l'istante dell'ultimo aggiornamento, manca un campo, e il codice non compila.

### A2. Si può fare in modo che sia il tipo a imporre l'intervallo da uno a centottanta?

*Tesi: 6.4 e config.rs · slide 6 e 11 · il tipo Minutes è fuori dalla tesi*

**Può essere chiesta così:** «Perché quel controllo non è nei tipi?» · «Che cosa succede se scrivo zero minuti?»

Sì, in parte. Si usa un tipo con i campi privati e una funzione che controlla il valore. Nel progetto Config funziona così. La funzione new controlla l'intervallo, e se il valore è sbagliato restituisce Err. Fuori dal suo modulo non posso costruire una Config non valida. Il controllo però avviene comunque a runtime, perché il valore arriva da un file. Il tipo intero, da solo, non lo impone.

**Se chiede di un tipo apposta:** Potrei creare un tipo Minutes, con il numero privato e una funzione che lo controlla. Con due sole durate, ho messo il controllo direttamente in Config.

### A3. Allora con Rust servono meno test?

*Tesi: 4.1, 5 e 7 · slide 9 e 11*

**Può essere chiesta così:** «Il compilatore sostituisce una parte dei test?»

Alcuni test non servono, ma quelli della logica restano. Per esempio, non devo provare un timer in esecuzione senza istante: quel codice non compila. E non devo provare un riferimento nullo. Invece il calcolo del tempo, le transizioni e i messaggi di errore li devo verificare, come in Java. Non ho misurato quanti test in meno servono: il progetto è piccolo.

### A4. Anche Java ha Optional. Che differenza c'è con Option?

*Tesi: 2.5 · slide 6 · Optional è fuori dalla tesi, verificato con Java 21*

**Può essere chiesta così:** «In Java si può evitare null con Optional, no?»

L'idea è simile: tutti e due dicono che un valore può mancare. La differenza è che in Java Optional è una classe di libreria, e null esiste ancora. Un riferimento normale può essere null, e anche una variabile di tipo Optional può essere null. In Rust un riferimento non può essere nullo. Se un valore può mancare, il tipo lo dichiara, e per usarlo devo considerare anche il caso None.

**Se dice che con unwrap si può non gestire None:** Sì, è vero. Con unwrap, se il valore manca, il programma va in panic. Però è una scelta esplicita, visibile nel codice.

### A5. In Java le eccezioni checked compaiono nella firma. Allora che differenza c'è con Result?

*Tesi: 2.5 · slide 6*

**Può essere chiesta così:** «Result non è come throws?»

Sì, è vero: le eccezioni checked compaiono nella firma, con throws. Nella presentazione parlavo delle unchecked, che invece possono non comparire. In Rust l'errore è un normale valore restituito. Se lo ignoro, il compilatore mi dà un avviso. Per propagarlo uso l'operatore punto interrogativo, che è visibile in ogni punto in cui l'errore risale. In Java, invece, la propagazione di un'eccezione è implicita.

### A6. Java ventuno ha sealed, record e switch con controllo di esaustività. Allora gli enum di Rust non sono un vantaggio?

*Tesi: 2.4 e 6.3 · slide 7 · il caso null è fuori dalla tesi, verificato con Java 21*

**Può essere chiesta così:** «Si potrebbe fare la stessa cosa in Java?»

Sì, è vero: con interfacce sealed, record e switch anche Java rappresenta alternative chiuse con dati diversi, e controlla l'esaustività. Nella tesi lo scrivo: la differenza riguarda più l'organizzazione delle operazioni che il linguaggio. Nella presentazione ho confrontato Rust con gli enum di Java, dove ogni costante è un unico oggetto. In Rust, invece, gli enum con dati sono la forma abituale: anche Option e Result sono enum.

**Se chiede se resta una differenza:** Sì. In Java una variabile di tipo sealed può essere null, e allora lo switch lancia una NullPointerException. In Rust questo caso non esiste.

### A7. Nell'esempio con push, come si corregge il programma?

*Tesi: 2.3 · slide 5 · le correzioni sono fuori dalla tesi, verificate con il compilatore*

**Può essere chiesta così:** «Come farebbe a far compilare quel codice?»

Ci sono due modi semplici. Il primo è usare primo prima di push. Il prestito finisce all'ultimo uso, quindi dopo posso modificare il vettore. Il secondo è copiare il valore, senza prenderlo in prestito. Gli elementi sono interi, e un intero si copia. Così primo non dipende più dal vettore. Con le stringhe, invece, la copia va chiesta con clone.

**Se chiede: e se il vettore ha già spazio libero?** Il compilatore rifiuta comunque il programma, perché applica soltanto la regola. Quindi a volte rifiuta anche un programma che funzionerebbe. È il prezzo di una regola semplice.

### A8. Rust controlla davvero tutto in compilazione? È sempre a costo zero?

*Tesi: 2.1, 2.3 e 6.4 · slide 2 · indice e overflow sono fuori dalla tesi, verificati*

**Può essere chiesta così:** «Quali controlli restano durante l'esecuzione?»

No, alcuni controlli restano a runtime. Per esempio, se l'indice di un vettore è fuori dai limiti, il programma va in panic. Oppure ci sono tipi, come RefCell, che spostano a runtime le regole di prestito. Nella presentazione il costo zero riguarda le regole dell'ownership, verificate dal compilatore. Nel mio progetto un controllo a runtime è quello dell'intervallo delle durate.

**Se chiede dell'overflow degli interi:** In debug provoca un panic. In release, se non cambio le impostazioni, il valore ricomincia da capo.

### A9. Che differenza c'è con C++ e con gli smart pointer?

*Tesi: 2.3 cita RAII · slide 2 e 4 · il resto è fuori dalla tesi*

**Può essere chiesta così:** «Anche in C++ la memoria si libera da sola, no?»

C++ ha un'idea simile, che si chiama RAII: una risorsa è legata alla durata del valore che la possiede. Anche unique pointer ha un solo proprietario. La differenza è chi controlla. In C++ posso usare un oggetto dopo averlo spostato, oppure tenere un riferimento non più valido, e di solito il programma compila. In Rust il compilatore rifiuta il programma.

### A10. Come ha sostituito il terminale e l'orologio nei test, senza un framework di mock come Mockito?

*Tesi: 4.3.1 e 5.2.1 · slide 10 · i nomi stub, spy e fake sono fuori dalla tesi*

**Può essere chiesta così:** «Ha usato dei mock?» · «È iniezione delle dipendenze?»

Non ho usato una libreria di mock. Il ciclo applicativo riceve come parametri tre operazioni: leggere un evento, leggere l'orologio e disegnare. È una forma di iniezione delle dipendenze. Nel programma reale passo le funzioni vere. Nel test passo closure che restituiscono eventi e istanti preparati prima. Il disegno, invece, salva una copia del modello, che alla fine controllo. Il compilatore verifica che le closure del test rispettino la stessa firma.

**Se chiede come si chiamano:** Le closure che danno eventi e istanti sono stub, perché restituiscono risposte preparate. La closure del disegno è una spy, perché registra ciò che riceve. Il TestBackend di Ratatui è un fake: funziona, ma solo in memoria.

### A11. Ha misurato la copertura dei test? Come lo farebbe?

*Tesi: 7 · i nomi degli strumenti sono fuori dalla tesi*

**Può essere chiesta così:** «Come sa che i test sono sufficienti?»

No, non l'ho misurata: è uno degli sviluppi indicati nelle conclusioni della tesi. Il progetto ha quarantatré test: trentaquattro unitari, sei di integrazione e tre della documentazione. Il primo passo è misurare quanta parte del codice i test eseguono. Il secondo è controllare se i test rilevano errori introdotti di proposito, cioè il mutation testing. In Rust ci sono strumenti per tutte e due le misure, per esempio cargo-llvm-cov e cargo-mutants.

**Se chiede se la copertura basta:** No. La copertura dice quali righe sono eseguite, non se il risultato è controllato. Per questo serve anche il mutation testing.

### A12. Come sarebbe la variante concorrente?

*Tesi: 2.3 e 7 · slide 12 · il canale è fuori dalla tesi*

**Può essere chiesta così:** «Rust aiuta con i thread?» · «Ha verificato le garanzie sulle data race?»

Un thread separato leggerebbe gli eventi della tastiera e li invierebbe al ciclo principale, per esempio con un canale. Il ciclo resterebbe l'unico proprietario del modello. Il compilatore controllerebbe che i dati passati tra i thread siano condivisi in modo sicuro. Lì i vincoli dell'ownership inciderebbero di più sulla progettazione: per questo la propongo come sviluppo.

**Se chiede delle data race:** Le regole di prestito le impediscono: sono accessi concorrenti non sincronizzati agli stessi dati, con almeno una scrittura. Nel mio progetto però non le ho messe alla prova, perché il programma è sequenziale.

**Se chiede dei deadlock:** No, quelli Rust non li impedisce. Dipendono dalla logica del programma.

## B. Il linguaggio

### B1. ★ Nella presentazione non ha parlato dei trait. Che differenza c'è con le interfacce Java?

*Tesi: 2.6 e 6.2*

Un trait descrive che cosa un tipo deve saper fare, come un'interfaccia Java. La differenza è dove si scrive l'implementazione. In Java la classe elenca le sue interfacce nella propria definizione. In Rust l'implementazione è un blocco separato dal tipo. Così posso implementare un mio trait anche per un tipo di libreria. Nel progetto uso Display per i messaggi di errore e FnMut per le operazioni del ciclo.

**Se chiede se ci sono limiti:** Sì, la orphan rule: il trait oppure il tipo deve essere del mio crate. Per esempio, non posso implementare Display per un vettore di stringhe, perché sono tutti e due della libreria standard.

### B2. ★ E se esse uno fosse un numero intero?

*Tesi: 2.3 · slide 4*

Allora il programma compila. Gli interi implementano il trait Copy: l'assegnazione copia il valore, e la prima variabile resta utilizzabile. Non c'è memoria nello heap da liberare, quindi non c'è il rischio di liberarla due volte.

### B3. ★ E se mi servono tutte e due le stringhe?

*Tesi: 2.3 · slide 4*

Ho due possibilità. Se mi serve una copia vera, chiamo clone: duplica anche i dati nello heap, e la copia è visibile nel codice. Se mi basta leggere, prendo un riferimento: la proprietà resta a esse uno.

### B4. ★ Che cosa succede in Java nel caso del vettore?

*Tesi: 2.3 · slide 5*

In Java la lista contiene riferimenti, quindi l'elemento letto resta valido anche dopo un add. Un problema simile c'è quando modifico una lista mentre la scorro con un ciclo. Il programma compila, e l'errore arriva in esecuzione, con una ConcurrentModificationException. E non è garantito che venga sempre rilevato.

### B5. ★ Rust garantisce che non ci siano memory leak?

*Tesi: 2.3*

No. Nel codice safe le regole escludono il doppio rilascio e l'uso di memoria già rilasciata. I memory leak invece sono possibili. Per esempio, due valori che si riferiscono a vicenda con un contatore di riferimenti, Rc, possono non essere mai rilasciati. Rust considera i leak sicuri per la memoria: evitarli non fa parte delle sue garanzie.

### B6. Il rilascio automatico vale solo per la memoria?

*Tesi: 2.3*

No, vale anche per altre risorse, per esempio file, connessioni e lock. Un tipo può implementare il trait Drop, e il rilascio avviene quando il proprietario esce dal suo blocco. In Java per queste risorse si usa try-with-resources.

### B7. Che cos'è un lifetime? Quando bisogna scriverlo?

*Tesi: 2.3 · slide 5*

Un lifetime è la durata di validità di un riferimento. Il compilatore lo usa per controllare che un riferimento non sia usato dopo il rilascio del valore. Di solito non serve scriverlo: il compilatore lo ricava con le regole di elisione. Si scrive, con annotazioni come apice a, solo quando la relazione tra i prestiti non è deducibile. Nel progetto non ne ho avuto bisogno: compare soprattutto apice static, per le stringhe letterali.

### B8. ★ Che cosa sono i tipi di dato algebrici?

*Tesi: 4.1 · non sono nella presentazione*

Sono tipi costruiti combinando altri tipi, con un prodotto o con una somma. Una struct è un prodotto: contiene tutti i campi insieme. Un enum è una somma: il valore è una sola delle varianti. Nel progetto Timer è un prodotto e TimerState è una somma. Il tipo somma permette di scrivere solo le combinazioni previste.

### B9. Come è rappresentato un enum in memoria?

*Tesi: 4.1 · la misura è fuori dalla tesi*

Come una tagged union: un discriminante dice quale variante è attiva, e lo spazio dei dati è condiviso tra le varianti. Quindi basta lo spazio della variante più grande. A volte il discriminante non occupa spazio in più. Per esempio, sul mio computer TimerState occupa trentadue byte, come una durata e un istante insieme.

### B10. ★ Come si usa un enum? Che cosa controlla il compilatore nel match?

*Tesi: 2.4, 4.3.2 e 6.3 · slide 7 · i cinque match sono stati contati su una copia del progetto*

Con il costrutto match. Il match confronta il valore con un pattern per ogni variante, e ne estrae i dati. Per esempio, quando premo Spazio e il timer è in esecuzione, il match estrae il tempo residuo e crea lo stato sospeso. Il match deve essere esaustivo: se aggiungo un quinto stato, il codice non compila finché non lo gestisco. Nel progetto il compilatore segnala cinque match. Però verifica solo che i casi ci siano tutti, non che ogni ramo faccia la cosa giusta: questo resta ai test.

**Se chiede del ramo con il trattino basso:** Un ramo generico, scritto con il trattino basso, copre anche i casi futuri, e allora il compilatore non mi avvisa. Però è una scelta esplicita, visibile nel codice: se nessun ramo copre una variante, il match non compila. Nel progetto succede nel metodo source di ConfigError, come scrivo nella sezione 6.3.

### B11. ★ Nel suo enum sono ancora possibili stati incoerenti?

*Tesi: 4.1 · slide 7 · l'esempio è fuori dalla tesi, verificato*

Sì, qualcuno resta. Per esempio, posso scrivere uno stato in esecuzione con tempo residuo zero: il tipo lo permette. È la funzione update che, quando il residuo è zero, passa a completato. Quindi l'enum esclude il timer in esecuzione senza istante, ma non tutti gli errori. Il resto tocca alla logica e ai test.

### B12. Quando si usa un panic e quando un Result?

*Tesi: 2.5 · slide 6*

Result si usa per gli errori previsti, che il chiamante può gestire. Per esempio, un file di configurazione sbagliato. Il panic si usa per gli errori non recuperabili, di solito errori di programmazione. Somiglia a un'eccezione unchecked di Java, ma non è il modo normale di segnalare un errore previsto.

### B13. Quando usa unwrap? Non è pericoloso?

*Tesi: 2.5 e 6.4*

unwrap provoca un panic se trova un errore o un None. È adatto quando un fallimento indica un errore di programmazione. Nel progetto lo uso solo nei test, dove un panic fa fallire il test: è proprio quello che voglio. Nel codice dell'applicazione gli errori previsti sono Result: il ciclo li propaga con il punto interrogativo, e main li trasforma in un messaggio. Il limite è che un panic non compare nella firma.

### B14. Che cosa fa l'operatore punto interrogativo?

*Tesi: 2.5*

Se il Result è Ok, estrae il valore. Se è Err, termina la funzione e restituisce l'errore al chiamante. Se serve, converte l'errore nel tipo dichiarato nella firma. Nel progetto il ciclo lo usa per gli errori di lettura e di disegno.

### B15. Che cos'è il codice unsafe? Perché non l'ha usato?

*Tesi: 1 e 2.1*

Il codice ordinario è safe: il compilatore ne verifica le regole. Alcune operazioni invece il compilatore non le può verificare, per esempio leggere la memoria attraverso un puntatore grezzo. Sono ammesse solo in blocchi marcati unsafe, e lì la responsabilità passa al programmatore. Il timer non ne ha bisogno: nel progetto non c'è nessun blocco unsafe. Per questo la tesi ne parla solo brevemente.

**Se chiede della libreria standard (fuori dalla tesi):** Sì, al suo interno usa unsafe, per esempio nel vettore. Le garanzie valgono se quelle parti sono corrette. Il vantaggio è che sono poche e marcate, quindi si sa dove controllare.

### B16. Perché println ha il punto esclamativo?

*Tesi: 2.8 · slide 4*

Perché è una macro, non una funzione. Il compilatore la espande in codice prima di compilarlo. Così può accettare un numero variabile di argomenti e controllare in compilazione la stringa di formato. In Java, con String format, un argomento mancante provoca un'eccezione in esecuzione.

### B17. Rust è un linguaggio a oggetti? Ha l'ereditarietà?

*Tesi: 2.4, 2.6 e 4.2*

Solo in parte. Ha l'incapsulamento, con i campi privati, e ha il polimorfismo, con i trait. Non ha le classi, e le struct non ereditano da altre struct. I dati stanno nelle struct, il comportamento nei blocchi impl. Il riuso passa per la composizione e per i trait.

### B18. Che differenza c'è tra let in Rust e final in Java?

*Tesi: 2.2*

In Rust una variabile è immutabile, salvo che scriva mut. In Java è il contrario: è modificabile, salvo final. Inoltre final blocca solo la riassegnazione: una lista final si può ancora modificare. In Rust, senza mut, attraverso quella variabile non posso modificare nemmeno il contenuto.

### B19. I garbage collector moderni hanno pause molto brevi. Il vantaggio di Rust c'è ancora?

*Tesi: 2.1 · slide 2*

Dipende dal programma. Per molte applicazioni le pause sono accettabili, e infatti ho detto che il garbage collector può introdurre pause. In Rust però la raccolta non c'è, e il momento del rilascio è prevedibile. Inoltre le stesse regole evitano anche altri errori, per esempio le data race.

### B20. Che differenza c'è tra Fn, FnMut e FnOnce? Perché nel ciclo ha scelto FnMut?

*Tesi: 2.7 e 6.2*

Sono tre trait che dicono come si può chiamare una closure. FnOnce permette una sola chiamata. FnMut permette chiamate ripetute, anche se la closure modifica ciò che ha catturato. Fn permette chiamate ripetute senza modifiche. Il ciclo chiama le operazioni a ogni giro, quindi FnOnce non basta. Nei test le closure modificano dati catturati: avanzano una sequenza di istanti e riempiono un vettore. Con Fn sarebbero escluse.

### B21. Che differenza c'è tra una closure Rust e una lambda Java?

*Tesi: 2.7*

Una lambda Java può usare solo variabili locali final o effectively final: non può riassegnarle. Una closure Rust può catturare una variabile in prestito condiviso, in prestito mutabile oppure prendendone la proprietà. E il tipo lo dichiara, con i trait Fn, FnMut e FnOnce. In Java un Supplier non dice se modifica qualcosa. In Rust questa informazione è nella firma.

### B22. Che cos'è la monomorfizzazione? Che differenza c'è con i generici di Java?

*Tesi: 2.6 e 6.2*

Per ogni tipo concreto con cui uso un codice generico, il compilatore genera una versione specializzata. Le chiamate sono risolte in compilazione, senza costi durante l'esecuzione: è un'astrazione a costo zero. In Java, invece, i generici sono cancellati in compilazione, con la type erasure. Nel progetto run loop è generico grazie a impl FnMut: il compilatore genera versioni diverse per le funzioni reali e per le closure dei test.

### B23. Che differenza c'è tra impl Trait e dyn Trait?

*Tesi: 2.6 e 6.2*

Con impl Trait il tipo concreto è noto in compilazione, quindi la chiamata è risolta staticamente. Con dyn Trait, cioè un trait object, la chiamata è risolta durante l'esecuzione, in base al tipo effettivo. È il comportamento abituale dei metodi di interfaccia in Java. Nel progetto ci sono tutti e due: run loop usa impl FnMut, e il metodo source degli errori restituisce un riferimento a dyn Error.

## C. Progettazione e caso di studio

### C1. ★ Perché proprio un Pomodoro Timer?

*Tesi: 1 · slide 3*

Mi serviva un programma piccolo, perché è lo strumento dell'analisi, non l'obiettivo. Però doveva contenere i problemi di un programma reale: uno stato che cambia nel tempo, i comandi dell'utente, un file di configurazione da validare, gli errori da segnalare e un'interfaccia da disegnare. Il Pomodoro Timer li contiene tutti, in poco codice.

### C2. ★ Perché ha confrontato Rust proprio con Java?

*Tesi: 1 e 2*

Perché Java è il linguaggio che conosco dal corso di laurea, e lo conosce anche chi ascolta. Così ogni caratteristica di Rust ha un termine di paragone noto. Inoltre Java usa il garbage collector, che è una delle tre strade per gestire la memoria. Nella tesi uso Java ventuno come riferimento.

### C3. ★ Perché update modifica il modello, invece di restituirne uno nuovo come nella Elm Architecture?

*Tesi: 4.3 e 6.1 · slide 8*

È una scelta di progetto, presentata anche nella documentazione di Ratatui. Il ciclo è sequenziale, quindi modificare il modello esistente è semplice. Il prestito mutabile dà a update un accesso esclusivo: mentre update lavora, nessun altro usa il timer. Se update ricevesse il timer per valore, ne prenderebbe la proprietà e dovrebbe restituirlo. La firma somiglierebbe a quella di Elm, ma la funzione potrebbe comunque modificare il timer prima di restituirlo.

### C4. ★ Il compilatore garantisce che tutte le transizioni passino da update?

*Tesi: 4.2*

Solo in parte. I campi di Timer sono privati, e in Rust un elemento privato è visibile solo al suo modulo e ai sottomoduli. Per questo update è un sottomodulo di timer: può modificare i campi, mentre la vista e l'input non possono. Però anche il modulo timer stesso potrebbe modificarli. Quindi concentrare le transizioni in update è una scelta di progetto, non un vincolo completo del compilatore.

### C5. Perché update riceve l'istante come argomento, invece di leggere l'orologio?

*Tesi: 4.3.2 · slide 10 · la sospensione del computer è fuori dalla tesi*

Così update non dipende dall'orologio del sistema: con gli stessi argomenti dà sempre lo stesso risultato. Nei test costruisco gli istanti a mano e simulo minuti senza attese. C'è un prezzo: chi chiama update deve passare istanti che non tornano indietro. È una condizione scritta nella documentazione, e il compilatore non la verifica. Nel programma reale uso Instant, un orologio monotono, che rispetta questa condizione.

**Se chiede che cosa succede quando il computer va in sospensione:** Dipende dal sistema operativo. La documentazione di Instant non specifica se quel tempo viene contato.

### C6. Perché il ciclo aspetta cento millisecondi? Il conto alla rovescia è preciso?

*Tesi: 4.3.1 e 4.3.2 · slide 8*

Il ciclo aspetta un tasto al massimo per cento millisecondi, così avanza anche senza input. Ma la precisione non dipende da questo valore. Il tempo sottratto dipende dagli istanti misurati, non dal numero di Tick. Se tra due aggiornamenti passano duecentocinquanta millisecondi, il timer toglie duecentocinquanta millisecondi. I cento millisecondi decidono soprattutto ogni quanto si aggiorna lo schermo.

### C7. Che cosa succede se premo Spazio proprio quando il tempo è scaduto?

*Tesi: 4.3.2*

update aggiorna prima il tempo e poi interpreta il comando. Quindi il timer passa prima a completato, e poi Spazio avvia l'altra fase. Senza questa regola, un comando arrivato in ritardo potrebbe sospendere una fase già finita. È una regola della logica, non del compilatore: per questo la verificano i test.

### C8. Perché i messaggi sono separati dai tasti?

*Tesi: 4.2 · slide 8*

update riceve messaggi dell'applicazione, come Toggle, Reset e Quit, e non tasti. La traduzione dai tasti ai messaggi sta nel modulo input. Per esempio, Quit arriva sia da q sia da Control C, e update non vede la differenza. Se voglio cambiare un tasto, modifico solo input. E posso testare le due parti separatamente.

### C9. ★ Che differenza c'è tra la Elm Architecture e MVC?

*Tesi: 4.3 per Elm · slide 8 · il confronto con MVC è fuori dalla tesi*

Anche MVC separa lo stato dalla vista. Nella forma classica di MVC la vista osserva il modello, e viene avvisata quando il modello cambia. Nella Elm Architecture il flusso va in una sola direzione: messaggio, aggiornamento, vista. Nel mio progetto non servono osservatori, perché il ciclo ridisegna la vista dopo ogni aggiornamento.

### C10. ★ Perché un enum e non il pattern State, con una classe per ogni stato?

*Tesi: 6.3 · la tesi descrive una classe per stato e il Visitor, ma non usa il nome State*

Dipende da che cosa cambia più spesso. Con un enum, aggiungere un'operazione è facile: scrivo un nuovo match. Con una classe per stato, aggiungere uno stato è facile: scrivo una nuova classe. Nel timer gli stati sono pochi e stabili, quindi ho scelto l'enum. Se aggiungo uno stato, il compilatore mi segnala i match da completare.

**Se chiede del Visitor:** Il Visitor raccoglie un'operazione in una classe separata, quindi il risultato è simile a un match. Però richiede una struttura in più, con il metodo accept.

### C11. ★ Se volesse aggiungere una pausa lunga, che cosa dovrebbe cambiare?

*Fuori dalla tesi · provato su una copia del progetto*

Aggiungerei una variante all'enum Phase. Il compilatore mi segnala subito quattro match da completare: la fase successiva, il nome, la durata e il colore nella vista. Poi aggiungerei la durata alla configurazione. La regola «una pausa lunga ogni quattro fasi», invece, è logica: la scrivo io e la verifico con i test.

### C12. Perché il progetto ha una libreria e un eseguibile separati?

*Tesi: 3.2.1 e 4.2*

Per poterlo testare meglio. La libreria contiene la logica, l'eseguibile si occupa solo dell'avvio. I test di integrazione sono crate separati: possono importare la libreria e usarla dall'esterno. L'eseguibile invece lo verifico avviandolo come processo.

### C13. Che cosa succede se il file di configurazione manca o è sbagliato?

*Tesi: 3.1 e 5.4.2 · slide 3*

Se il file focus.toml manca, uso le durate predefinite: venticinque minuti di concentrazione e cinque di pausa. Se il file c'è ma non è valido, il programma si ferma prima di aprire l'interfaccia. Stampa un messaggio con il file, il campo e il motivo, e termina con codice di uscita uno. Il test di avvio verifica proprio questo caso.

### C14. Perché la funzione new di Config riceve un i64, ma salva i minuti come u64?

*Tesi: 2.2 e 6.4 · slide 6 · il motivo dell'i64 è nel codice, in config.rs*

La libreria toml legge i numeri interi come i64, cioè con segno. Se l'utente scrive un numero negativo, voglio segnalare «valore fuori intervallo», con il valore scritto, e non un errore di tipo. Quindi new riceve un i64 e controlla l'intervallo da uno a centottanta. Dopo il controllo salvo il valore come u64, senza segno, perché una durata non può essere negativa.

### C15. Perché legge il file TOML a mano, senza serde?

*Fuori dalla tesi · da adattare: controlla che il motivo sia il tuo*

Il file ha solo due chiavi, quindi leggo la tabella e controllo i campi uno per uno. Così ogni errore ha la sua variante in ConfigError: campo sconosciuto, campo mancante, tipo sbagliato, valore fuori intervallo. Con serde il codice di lettura sarebbe più breve.

### C16. Che cosa succede al terminale se il programma va in panic?

*Tesi: 3.3 e 5.4.2*

Il terminale lo prepara la funzione run di Ratatui: attiva la raw mode e una schermata alternativa. Se il ciclo restituisce un errore, run ripristina comunque il terminale. In caso di panic, un panic hook installato all'avvio tenta lo stesso ripristino. Questo però non è verificato dai miei test: il test di avvio controlla solo l'errore di configurazione, prima che il terminale venga preparato.

**Se chiede che cos'è la raw mode:** È una modalità del terminale. Il programma riceve subito ogni tasto, senza aspettare Invio, e il carattere non viene mostrato.

### C17. Perché un'interfaccia testuale, e perché Ratatui?

*Tesi: 3.1, 4.3.3 e 5.2.3*

Volevo un'interfaccia semplice, per concentrare l'analisi sul linguaggio e non sulla grafica. Ratatui costruisce l'interfaccia in un buffer in memoria e invia al terminale solo le differenze. Questo buffer mi ha permesso anche di testare la vista senza un terminale reale, con il TestBackend.

### C18. Ridisegna tutto a ogni giro? Non è uno spreco?

*Tesi: 4.3.3 · slide 8*

La vista descrive ogni volta tutta l'interfaccia: si chiama immediate mode. Però il disegno avviene in un buffer in memoria. Ratatui lo confronta con quello precedente e invia al terminale solo le celle cambiate. Quindi non riscrive tutto lo schermo.

### C19. ★ Quanto è grande il programma?

*Fuori dalla tesi · righe non vuote, commenti compresi*

Circa seicento righe di codice e circa ottocento righe di test. I test sono quarantatré. Il codice è diviso in sei moduli, più il file di avvio.

### C20. Funziona anche su altri sistemi? Può mostrarlo?

*Tesi: 3.3 · «altri sistemi» è fuori dalla tesi*

Uso Crossterm, una libreria multipiattaforma che supporta Windows, Linux e macOS. [Di' solo i sistemi su cui l'hai provato davvero: io l'ho provato su …]

**Prima della discussione:** prepara il programma già compilato, con un file focus.toml da un minuto. Se chiedono di vederlo, basta avviarlo.

## D. Testing

### D1. ★ Che differenza c'è tra test unitari e test di integrazione nel suo progetto?

*Tesi: 5.1 e 5.4 · slide 9*

I test unitari stanno in un sottomodulo tests, accanto al codice. Possono accedere anche agli elementi privati, come la funzione run loop. I test di integrazione stanno nella cartella tests: sono compilati come crate separati e usano solo l'API pubblica. Nel progetto, un file collega configurazione, input, modello e vista. Un altro avvia l'eseguibile come processo e controlla l'errore di avvio.

### D2. Il test del ciclo usa anche update e input. È ancora un test unitario?

*Tesi: 5.2.1 · slide 10*

Sì, perché verifica una sola funzione, run loop, e sta nel suo modulo. Però non è isolato da tutto: usa il modello, la conversione degli eventi e update del progetto. Ho sostituito solo le dipendenze esterne: tastiera, orologio e terminale. Nella tesi lo scrivo: stare nel modulo tests non significa essere isolati da tutte le altre funzioni.

### D3. ★ È giusto testare una funzione privata?

*Tesi: 5.1 e 5.2.1 · il commento sullo svantaggio è fuori dalla tesi*

In Rust è previsto: il sottomodulo tests vede anche gli elementi privati. Ho verificato run loop direttamente, perché la funzione pubblica run apre il terminale reale. C'è uno svantaggio: il test dipende da un dettaglio interno. Se cambio la firma di run loop, devo adeguare anche il test.

### D4. A che cosa servono i test della documentazione, se ripetono i test unitari?

*Tesi: 5.3 · slide 9*

Lo scopo è diverso. Un test della documentazione mantiene corretto l'esempio d'uso: se cambio l'API e l'esempio non funziona più, cargo test lo segnala. I test unitari, invece, approfondiscono anche i casi limite. Nel progetto ci sono tre esempi di questo tipo: per la funzione new di Config, per Timer e per update. Quello di update mostra che il tempo in sospensione non viene contato.

### D5. Come verifica la vista? Perché cerca dei testi invece di confrontare tutto lo schermo?

*Tesi: 5.2.3 · slide 10*

Uso il TestBackend di Ratatui: la vista disegna in un buffer in memoria, senza un terminale reale. Poi controllo il buffer, con due criteri. Per l'avviso del terminale troppo piccolo confronto tutto il buffer, anche il colore. Per la schermata principale cerco solo i testi attesi. Così posso cambiare la disposizione dell'interfaccia senza rompere i test, purché i testi restino.

### D6. ★ Che cosa manca rispetto a JUnit?

*Slide 9 · il confronto con JUnit è fuori dalla tesi*

Rust offre l'essenziale: le funzioni di test, le asserzioni e un solo comando. JUnit offre di più, per esempio i test parametrici e i metodi eseguiti prima e dopo ogni test. In Rust si aggiungono con librerie esterne. Nel progetto non ne ho avuto bisogno: per provare più casi uso un ciclo, e per la preparazione uso funzioni di supporto.

### D7. ★ Che cosa non ha testato?

*Tesi: 5.4.2*

I test automatici non coprono una sessione interattiva reale: la lettura vera della tastiera, e l'apertura e il ripristino del terminale. Sono le parti più vicine a Crossterm e a Ratatui. Le ho tenute molto piccole: poche righe, nelle funzioni run e next event. La logica sta nelle altre funzioni, che si possono testare.

### D8. Quanto durano i test?

*Fuori dalla tesi · misurato: circa 1,3 secondi, senza la compilazione*

Poco più di un secondo in tutto, perché nessun test aspetta davvero. I trentaquattro test unitari, compreso quello di un minuto, durano insieme circa un centesimo di secondo.

**Se chiede se girano in parallelo:** Sì, per impostazione predefinita i test di uno stesso file eseguibile girano su più thread. Per questo non condividono dati: i test con i file usano cartelle temporanee diverse.

### D9. Ha usato un'integrazione continua?

*Fuori dalla tesi*

No, non ho configurato un'integrazione continua: non era l'oggetto della tesi. I controlli sono comandi di Cargo eseguiti in locale, per esempio cargo test per i test e cargo clippy per l'analisi statica. Aggiungere una pipeline che li esegue a ogni modifica sarebbe semplice.

### D10. Conosce il property-based testing? Si potrebbe applicare?

*Fuori dalla tesi*

Sì, si potrebbe applicare a update. Genererei sequenze casuali di messaggi e di istanti. Poi controllerei una proprietà, per esempio: il tempo residuo non supera mai la durata della fase. Nel progetto non l'ho usato.

## E. Risultati e limiti

### E1. ★ Può riassumere il risultato della tesi in poche parole?

*Tesi: 7 · slide 11 e 12*

Il compilatore verifica ciò che i tipi esprimono: stati coerenti, assenza ed errori nelle firme, accesso esclusivo al modello, match completi. La logica applicativa resta al programmatore e ai test: l'intervallo delle durate, il calcolo del tempo, le transizioni e i messaggi. La progettazione decide quanto il programma si può testare. Il prezzo di queste garanzie è l'esplicitezza.

### E2. ★ Quali svantaggi di Rust ha incontrato?

*Tesi: 6.4 · slide 12*

Il principale è il prezzo dell'esplicitezza. Devo definire i contratti nei tipi prima di comporre le operazioni. Se cambio un tipo, devo adeguare il codice che lo usa. Il compilatore però mi aiuta a trovare quei punti. L'inferenza dei tipi e l'operatore punto interrogativo riducono il codice da scrivere. Il mio programma è piccolo, quindi non posso dare un giudizio generale sulla produttività.

### E3. ★ Perché non ha misurato le prestazioni?

*Tesi: 1*

Non era la domanda della tesi: la tesi riguarda che cosa garantisce il compilatore e che cosa resta ai test. Inoltre il timer passa quasi tutto il tempo ad aspettare un tasto, quindi le prestazioni non sono un problema per questo programma. Per un confronto serio servirebbe un programma diverso, con un carico di lavoro da misurare.

### E4. In concreto, che cosa resta al programmatore?

*Tesi: 4.1, 4.2 e 7 · slide 11*

Tre cose: scrivere la logica, scegliere i tipi e organizzare il programma. La logica è il calcolo del tempo, le transizioni e i messaggi di errore: i test la controllano, nei casi che ho scritto. Per i tipi, l'alternativa con i campi separati compilava, ma permetteva uno stato incoerente. Per l'organizzazione, ho scelto io di concentrare le transizioni in update.

### E5. ★ Quando userebbe Rust e quando Java?

*Tesi: 2.1 · il giudizio è fuori dalla tesi*

Dipende dal programma. Userei Rust quando servono prestazioni prevedibili e un controllo diretto delle risorse, per esempio nella programmazione di sistema. Userei Java quando le pause del garbage collector sono accettabili, e contano di più le librerie già disponibili e l'esperienza del gruppo. Non c'è un linguaggio migliore in assoluto.

### E6. ★ Dove si usa Rust nel mondo reale?

*Fuori dalla tesi · fonti: [LWN, 10 dicembre 2025](https://lwn.net/Articles/1049831/) e [Google, 13 novembre 2025](https://blog.google/security/rust-in-android-move-fast-fix-things/)*

Soprattutto nella programmazione di sistema. Per esempio, nel kernel Linux Rust non è più considerato sperimentale da dicembre duemilaventicinque. Google lo usa in Android. Secondo Google, il codice Rust di Android ha molti meno errori di memoria di quello in C e C++.

### E7. ★ Che cosa farebbe diversamente?

*Fuori dalla tesi · da adattare: è una proposta basata sul codice*

Cambierei la vista. Adesso riceve un Frame di Ratatui, quindi nei test devo creare un terminale con il TestBackend. Se implementasse il trait Widget, potrei disegnarla direttamente in un buffer, e i test sarebbero più semplici. Poi misurerei da subito la copertura dei test.

### E8. Che cosa aggiungerebbe al programma?

*Tesi: 4.3.2 e 7 · la notifica è fuori dalla tesi*

Per la tesi, la variante concorrente, che è lo sviluppo più interessante. Per l'utente, una notifica alla fine della fase. Il programma è già pronto: update restituisce la fase appena conclusa, e adesso il ciclo ignora questo valore.

### E9. Le conclusioni valgono anche per programmi più grandi?

*Tesi: 6.4 e 7 · slide 12*

Solo in parte. Le garanzie del compilatore sono le stesse, perché dipendono dal linguaggio. I costi invece possono cambiare: in un programma grande o concorrente i vincoli dell'ownership pesano di più. Per questo nella tesi scrivo che il caso di studio non permette giudizi generali.

### E10. Qual è il contributo della tesi?

*Tesi: 1 e 7 · da adattare*

Non propongo una tecnica nuova. Il contributo è un caso di studio completo: progettazione, sviluppo e test di un programma reale. Su questo programma ho mostrato, con esempi concreti, che cosa garantisce il compilatore e che cosa resta al programmatore e ai test.

### E11. Rust è difficile da imparare? Lo consiglierebbe?

*Da adattare*

All'inizio sì, soprattutto l'ownership e il borrowing. Il compilatore però aiuta, perché i messaggi di errore sono chiari. Lo consiglierei a chi conosce già un altro linguaggio, perché insegna a pensare a chi possiede un valore e a chi lo può modificare.

## F. Domande personali (da adattare)

### F1. ★ Perché ha scelto Rust?

*Il tema è stato proposto dal relatore*

Il tema mi è stato proposto dal relatore, e mi ha interessato. Rust segue una strada diversa dai linguaggi studiati nel corso: molti controlli passano dall'esecuzione alla compilazione. Volevo vedere che cosa cambia in pratica, su un programma vero, e dove finiscono queste garanzie.

### F2. ★ Che cosa è stato più difficile?

*Da adattare: è solo una proposta*

Progettare i tipi prima di scrivere le operazioni. Il compilatore mi obbliga a decidere presto che cosa può mancare, che cosa può fallire e chi può modificare il modello. All'inizio sembra un rallentamento. Poi però queste decisioni rendono il codice più chiaro, e anche più facile da testare.

### F3. ★ Ha scritto i test prima del codice, con il Test-Driven Development?

*Coerente con la cronologia git*

Non in modo rigoroso. Ho scritto i test insieme al codice o subito dopo, un modulo alla volta. I test di integrazione li ho scritti per ultimi. Però ho progettato il codice per essere testato: update riceve il tempo come argomento, e il ciclo riceve le operazioni come parametri.

### F4. Come ha imparato Rust?

*Da adattare*

Ho studiato soprattutto il libro ufficiale, The Rust Programming Language, e la documentazione della libreria standard. Poi ho imparato scrivendo il progetto, e leggendo gli errori del compilatore. [Aggiungi altro, se è vero.]

### F5. Che cosa ha imparato da questo lavoro?

*Da adattare*

Ho imparato a scrivere le decisioni nei tipi. Prima pensavo ai test come a qualcosa che viene dopo. Adesso penso a come testare il codice già mentre lo progetto. È una cosa che posso usare anche in Java.

### F6. Quanto tempo ha richiesto?

*Da adattare: nella cronologia git il codice del timer va dal 29 settembre al 5 ottobre, i PDF della tesi sono dell'11 novembre*

[Circa … mesi in tutto.] La parte più lunga è stata [studiare il linguaggio / scrivere la tesi]. Il codice è piccolo, quindi ha richiesto meno tempo.

### F7. Ha usato strumenti di intelligenza artificiale?

*Da completare: di' solo ciò che è vero, e prepara una risposta breve*

[Sì, li ho usati per … / No.] Ho controllato i risultati con [il compilatore e i test, per il codice] e con [la documentazione ufficiale citata in bibliografia, per il testo]. [Una cosa che ho deciso io: …]

### F8. Che cosa farà dopo la laurea?

*Da completare*

[Una frase sola: magistrale, lavoro, oppure «sto ancora decidendo».]
