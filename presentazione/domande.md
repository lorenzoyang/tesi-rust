# Domande della commissione e risposte

**Progettazione, sviluppo e testing in Rust: un caso di studio**

- **Domande:** 40, in sei gruppi
- **Durata di una risposta:** da 20 a 40 secondi
- **Da sapere bene:** il gruppo A. Degli altri gruppi ricorda almeno la prima frase di ogni risposta.

## Come usare questo file

La fase delle domande dura circa due minuti. Di solito arrivano una o due domande, a volte con una piccola domanda successiva. Per questo le risposte sono brevi.

Ogni risposta comincia con una frase che risponde subito alla domanda. Poi viene un esempio dal progetto. Se ti interrompono dopo la prima frase, hai già risposto.

Sotto ogni domanda c'è la sezione della tesi da rileggere. «Fuori dalla tesi» indica un'informazione corretta che però la tesi non contiene: usala solo se ti senti sicuro. «Da adattare» indica una risposta personale: correggila con la tua esperienza reale.

## Frasi utili

| Situazione | Che cosa dire |
|---|---|
| Non hai capito la domanda | «Mi scusi, può ripetere la domanda?» |
| La domanda può avere due significati | «Intende … oppure …?» |
| Ti serve un momento per pensare | «Rispondo con un esempio del mio progetto.» |
| Non conosci la risposta | «Nella tesi non l'ho approfondito. Posso dire però che …» |
| Hai finito di rispondere | Fermati. Non serve aggiungere altro. |

## A. Le domande più probabili

### A1. Nella presentazione non ha parlato dei trait. Che differenza c'è con le interfacce Java?

*Tesi: 2.6 e 6.2*

Un trait descrive che cosa un tipo deve saper fare, come un'interfaccia Java. La differenza è dove si scrive l'implementazione. In Java la classe elenca le sue interfacce nella propria definizione. In Rust l'implementazione è un blocco separato dal tipo. Così posso implementare un mio trait anche per un tipo di libreria. Nel progetto uso Display per i messaggi di errore e FnMut per le operazioni del ciclo.

**Se chiede se ci sono limiti:** Sì, la orphan rule: il trait oppure il tipo deve essere del mio crate. Per esempio, non posso implementare Display per un vettore di stringhe, perché sono tutti e due della libreria standard.

### A2. In Java le eccezioni checked compaiono nella firma. Allora che differenza c'è con Result?

*Tesi: 2.5 · nasce dalla slide 6*

Sì, è vero: le eccezioni checked compaiono nella firma, con throws. Nella presentazione parlavo delle unchecked, che invece possono non comparire. In Rust l'errore è un normale valore restituito. Se lo ignoro, il compilatore mi dà un avviso. Per propagarlo uso l'operatore punto interrogativo, che è visibile in ogni punto in cui l'errore risale. In Java, invece, la propagazione di un'eccezione è implicita.

### A3. Java ventuno ha sealed, record e switch con controllo di esaustività. Allora gli enum di Rust non sono un vantaggio?

*Tesi: 2.4 e 6.3 · nasce dalla slide 7*

Sì, è vero: con interfacce sealed, record e switch anche Java rappresenta alternative chiuse con dati diversi, e controlla l'esaustività. Nella tesi lo scrivo: la differenza riguarda più l'organizzazione delle operazioni che il linguaggio. Nella presentazione ho confrontato Rust con gli enum di Java, dove ogni costante è un unico oggetto. In Rust, invece, gli enum con dati sono la forma abituale: anche Option e Result sono enum.

### A4. Ha misurato la copertura dei test? Come lo farebbe?

*Tesi: 7 · i nomi degli strumenti sono fuori dalla tesi*

No, non l'ho misurata: è uno degli sviluppi indicati nelle conclusioni. Il progetto ha quarantatré test: trentaquattro unitari, sei di integrazione e tre della documentazione. Il primo passo è misurare quanta parte del codice i test eseguono. Il secondo è controllare se i test rilevano errori introdotti di proposito, cioè il mutation testing. In Rust ci sono strumenti per tutte e due le misure, per esempio cargo-llvm-cov e cargo-mutants.

### A5. Come ha sostituito il terminale e l'orologio nei test, senza un framework di mock come Mockito?

*Tesi: 4.3.1 e 5.2.1 · nasce dalla slide 10*

Non ho usato una libreria di mock. Il ciclo applicativo riceve come parametri tre operazioni: leggere un evento, leggere l'orologio e disegnare. È una forma di iniezione delle dipendenze. Nel programma reale passo le funzioni vere. Nel test passo closure che restituiscono eventi e istanti preparati prima. Il disegno, invece, salva una copia del modello, che alla fine controllo. Il compilatore verifica che le closure del test rispettino la stessa firma.

### A6. Perché update modifica il modello, invece di restituirne uno nuovo come nella Elm Architecture?

*Tesi: 4.3 e 6.1 · nasce dalla slide 8*

È una scelta di progetto, presentata anche nella documentazione di Ratatui. Il ciclo è sequenziale, quindi modificare il modello esistente è semplice. Il prestito mutabile dà a update un accesso esclusivo: mentre update lavora, nessun altro usa il timer. Se update ricevesse il timer per valore, ne prenderebbe la proprietà e dovrebbe restituirlo. La firma somiglierebbe a quella di Elm, ma la funzione potrebbe comunque modificare il timer prima di restituirlo.

### A7. Il compilatore garantisce che tutte le transizioni passino da update?

*Tesi: 4.2*

Solo in parte. I campi di Timer sono privati, e in Rust un elemento privato è visibile solo al suo modulo e ai sottomoduli. Per questo update è un sottomodulo di timer: può modificare i campi, mentre la vista e l'input non possono. Però anche il modulo timer stesso potrebbe modificarli. Quindi concentrare le transizioni in update è una scelta di progetto, non un vincolo completo del compilatore.

### A8. Rust garantisce che non ci siano memory leak?

*Tesi: 2.3*

No. Nel codice safe le regole escludono il doppio rilascio e l'uso di memoria già rilasciata. I memory leak invece sono possibili. Per esempio, due valori che si riferiscono a vicenda con un contatore di riferimenti, Rc, possono non essere mai rilasciati. Rust considera i leak sicuri per la memoria: evitarli non fa parte delle sue garanzie.

### A9. Le regole di prestito impediscono anche le data race? Le ha verificate?

*Tesi: 2.3 e 7*

Sì, le regole di prestito impediscono le data race, cioè gli accessi concorrenti non sincronizzati agli stessi dati, con almeno una scrittura. Nel mio progetto però non le ho messe alla prova, perché il programma è sequenziale. Per questo, come sviluppo futuro, propongo una variante concorrente, con la lettura degli eventi in un thread separato. Lì i vincoli dell'ownership inciderebbero di più sulla progettazione.

## B. Il linguaggio

### B1. Che cos'è un lifetime? Quando bisogna scriverlo?

*Tesi: 2.3*

Un lifetime è la durata di validità di un riferimento. Il compilatore lo usa per controllare che un riferimento non sia usato dopo il rilascio del valore. Di solito non serve scriverlo: il compilatore lo ricava con le regole di elisione. Si scrive, con annotazioni come apice a, solo quando la relazione tra i prestiti non è deducibile. Nel progetto non ne ho avuto bisogno: compare soprattutto apice static, per le stringhe letterali.

### B2. Che differenza c'è tra Fn, FnMut e FnOnce? Perché nel ciclo ha scelto FnMut?

*Tesi: 2.7 e 6.2*

Sono tre trait che dicono come si può chiamare una closure. FnOnce permette una sola chiamata. FnMut permette chiamate ripetute, anche se la closure modifica ciò che ha catturato. Fn permette chiamate ripetute senza modifiche. Il ciclo chiama le operazioni a ogni giro, quindi FnOnce non basta. Nei test le closure modificano dati catturati: avanzano una sequenza di istanti e riempiono un vettore. Con Fn sarebbero escluse.

### B3. Che differenza c'è tra una closure Rust e una lambda Java?

*Tesi: 2.7*

Una lambda Java può usare solo variabili locali final o effectively final: non può riassegnarle. Una closure Rust può catturare una variabile in prestito condiviso, in prestito mutabile oppure prendendone la proprietà. E il tipo lo dichiara, con i trait Fn, FnMut e FnOnce. In Java un Supplier non dice se modifica qualcosa. In Rust questa informazione è nella firma.

### B4. Che cos'è la monomorfizzazione? Che differenza c'è con i generici di Java?

*Tesi: 2.6 e 6.2*

Per ogni tipo concreto con cui uso un codice generico, il compilatore genera una versione specializzata. Le chiamate sono risolte in compilazione, senza costi durante l'esecuzione: è un'astrazione a costo zero. In Java, invece, i generici sono cancellati in compilazione, con la type erasure. Nel progetto run loop è generico grazie a impl FnMut: il compilatore genera versioni diverse per le funzioni reali e per le closure dei test.

### B5. Che differenza c'è tra impl Trait e dyn Trait?

*Tesi: 2.6 e 6.2*

Con impl Trait il tipo concreto è noto in compilazione, quindi la chiamata è risolta staticamente. Con dyn Trait, cioè un trait object, la chiamata è risolta durante l'esecuzione, in base al tipo effettivo. È il comportamento abituale dei metodi di interfaccia in Java. Nel progetto ci sono tutti e due: run loop usa impl FnMut, e il metodo source degli errori restituisce un riferimento a dyn Error.

### B6. Che cos'è il codice unsafe? Perché non l'ha usato?

*Tesi: 1 e 2.1*

Il codice ordinario è safe: il compilatore ne verifica le regole. Alcune operazioni invece il compilatore non le può verificare, per esempio leggere la memoria attraverso un puntatore grezzo. Sono ammesse solo in blocchi marcati unsafe, e lì la responsabilità passa al programmatore. Il timer non ne ha bisogno: nel progetto non c'è nessun blocco unsafe. Per questo la tesi ne parla solo brevemente.

### B7. Quando usa unwrap? Non è pericoloso?

*Tesi: 2.5 e 6.4*

unwrap provoca un panic se trova un errore o un None. È adatto quando un fallimento indica un errore di programmazione. Nel progetto lo uso solo nei test, dove un panic fa fallire il test: è proprio quello che voglio. Nel codice dell'applicazione gli errori previsti sono Result: il ciclo li propaga con il punto interrogativo, e main li trasforma in un messaggio. Il limite è che un panic non compare nella firma.

### B8. Perché la funzione new di Config riceve un i64, ma salva i minuti come u64?

*Tesi: 2.2 e 6.4 · il motivo dell'i64 è nel codice, in config.rs*

La libreria toml legge i numeri interi come i64, cioè con segno. Se l'utente scrive un numero negativo, voglio segnalare «valore fuori intervallo», con il valore scritto, e non un errore di tipo. Quindi new riceve un i64 e controlla l'intervallo da uno a centottanta. Dopo il controllo salvo il valore come u64, senza segno, perché una durata non può essere negativa.

### B9. Come si usa un enum? Che cosa controlla il compilatore nel match?

*Tesi: 2.4, 4.3.2 e 6.3 · nasce dalla slide 7*

Con il costrutto match. Il match confronta il valore con un pattern per ogni variante, e ne estrae i dati. Per esempio, quando premo Spazio e il timer è in esecuzione, il match estrae il tempo residuo e crea lo stato sospeso. Il match deve essere esaustivo: se aggiungo un quinto stato, il codice non compila finché non lo gestisco. Il compilatore però verifica solo che i casi ci siano tutti, non che ogni ramo faccia la cosa giusta: questo resta ai test.

**Se chiede del ramo con il trattino basso:** Un ramo generico, scritto con il trattino basso, copre anche i casi futuri, e allora il compilatore non mi avvisa. Però è una scelta esplicita, visibile nel codice: se nessun ramo copre una variante, il match non compila. Nel progetto succede nel metodo source di ConfigError, come scrivo nella sezione 6.3.

## C. Progettazione e caso di studio

### C1. Perché proprio un Pomodoro Timer?

*Tesi: 1*

Mi serviva un programma piccolo, perché è lo strumento dell'analisi, non l'obiettivo. Però doveva contenere i problemi di un programma reale: uno stato che cambia nel tempo, i comandi dell'utente, un file di configurazione da validare, gli errori da segnalare e un'interfaccia da disegnare. Il Pomodoro Timer li contiene tutti, in poco codice.

### C2. Perché ha confrontato Rust proprio con Java?

*Tesi: 1 e 2*

Perché Java è il linguaggio che conosco dal corso di laurea, e lo conosce anche chi ascolta. Così ogni caratteristica di Rust ha un termine di paragone noto. Inoltre Java usa il garbage collector, che è una delle tre strade per gestire la memoria. Nella tesi uso Java ventuno come riferimento.

### C3. Perché update riceve l'istante come argomento, invece di leggere l'orologio?

*Tesi: 4.3.2*

Così update non dipende dall'orologio del sistema: con gli stessi argomenti dà sempre lo stesso risultato. Nei test costruisco gli istanti a mano e simulo minuti senza attese. C'è un prezzo: chi chiama update deve passare istanti che non tornano indietro. È una condizione scritta nella documentazione, e il compilatore non la verifica. Nel programma reale uso Instant, un orologio monotono, che rispetta questa condizione.

### C4. Perché il ciclo aspetta cento millisecondi? Il conto alla rovescia è preciso?

*Tesi: 4.3.1 e 4.3.2*

Il ciclo aspetta un tasto al massimo per cento millisecondi, così avanza anche senza input. Ma la precisione non dipende da questo valore. Il tempo sottratto dipende dagli istanti misurati, non dal numero di Tick. Se tra due aggiornamenti passano duecentocinquanta millisecondi, il timer toglie duecentocinquanta millisecondi. I cento millisecondi decidono soprattutto ogni quanto si aggiorna lo schermo.

### C5. Che cosa succede se premo Spazio proprio quando il tempo è scaduto?

*Tesi: 4.3.2*

update aggiorna prima il tempo e poi interpreta il comando. Quindi il timer passa prima a completato, e poi Spazio avvia l'altra fase. Senza questa regola, un comando arrivato in ritardo potrebbe sospendere una fase già finita. È una regola della logica, non del compilatore: per questo la verificano i test.

### C6. Perché i messaggi sono separati dai tasti?

*Tesi: 4.2*

update riceve messaggi dell'applicazione, come Toggle, Reset e Quit, e non tasti. La traduzione dai tasti ai messaggi sta nel modulo input. Per esempio, Quit arriva sia da q sia da Control C, e update non vede la differenza. Se voglio cambiare un tasto, modifico solo input. E posso testare le due parti separatamente.

### C7. Che cosa succede al terminale se il programma va in panic?

*Tesi: 3.3 e 5.4.2*

Il terminale lo prepara la funzione run di Ratatui: attiva la raw mode e una schermata alternativa. Se il ciclo restituisce un errore, run ripristina comunque il terminale. In caso di panic, un panic hook installato all'avvio tenta lo stesso ripristino. Questo però non è verificato dai miei test: il test di avvio controlla solo l'errore di configurazione, prima che il terminale venga preparato.

### C8. Che cosa succede se il file di configurazione manca o è sbagliato?

*Tesi: 3.1 e 5.4.2*

Se il file focus.toml manca, uso le durate predefinite: venticinque minuti di concentrazione e cinque di pausa. Se il file c'è ma non è valido, il programma si ferma prima di aprire l'interfaccia. Stampa un messaggio con il file, il campo e il motivo, e termina con codice di uscita uno. Il test di avvio verifica proprio questo caso.

### C9. Perché un'interfaccia testuale, e perché Ratatui?

*Tesi: 3.1, 4.3.3 e 5.2.3*

Volevo un'interfaccia semplice, per concentrare l'analisi sul linguaggio e non sulla grafica. Ratatui costruisce l'interfaccia in un buffer in memoria e invia al terminale solo le differenze. Questo buffer mi ha permesso anche di testare la vista senza un terminale reale, con il TestBackend.

## D. Testing

### D1. Che differenza c'è tra test unitari e test di integrazione nel suo progetto?

*Tesi: 5.1 e 5.4*

I test unitari stanno in un sottomodulo tests, accanto al codice. Possono accedere anche agli elementi privati, come la funzione run loop. I test di integrazione stanno nella cartella tests: sono compilati come crate separati e usano solo l'API pubblica. Nel progetto, un file collega configurazione, input, modello e vista. Un altro avvia l'eseguibile come processo e controlla l'errore di avvio.

### D2. Il test del ciclo usa anche update e input. È ancora un test unitario?

*Tesi: 5.2.1*

Sì, perché verifica una sola funzione, run loop, e sta nel suo modulo. Però non è isolato da tutto: usa il modello, la conversione degli eventi e update del progetto. Ho sostituito solo le dipendenze esterne: tastiera, orologio e terminale. Nella tesi lo scrivo: stare nel modulo tests non significa essere isolati da tutte le altre funzioni.

### D3. A che cosa servono i test della documentazione, se ripetono i test unitari?

*Tesi: 5.3*

Lo scopo è diverso. Un test della documentazione mantiene corretto l'esempio d'uso: se cambio l'API e l'esempio non funziona più, cargo test lo segnala. I test unitari, invece, approfondiscono anche i casi limite. Nel progetto ci sono tre esempi di questo tipo: per la funzione new di Config, per Timer e per update. Quello di update mostra che il tempo in sospensione non viene contato.

### D4. Come verifica la vista? Perché cerca dei testi invece di confrontare tutto lo schermo?

*Tesi: 5.2.3*

Uso il TestBackend di Ratatui: la vista disegna in un buffer in memoria, senza un terminale reale. Poi controllo il buffer, con due criteri. Per l'avviso del terminale troppo piccolo confronto tutto il buffer, anche il colore. Per la schermata principale cerco solo i testi attesi. Così posso cambiare la disposizione dell'interfaccia senza rompere i test, purché i testi restino.

### D5. Ha usato un'integrazione continua?

*Fuori dalla tesi*

No, non ho configurato un'integrazione continua: non era l'oggetto della tesi. I controlli sono comandi di Cargo eseguiti in locale, per esempio cargo test per i test e cargo clippy per l'analisi statica. Aggiungere una pipeline che li esegue a ogni modifica sarebbe semplice.

## E. Risultati e limiti

### E1. Può riassumere il risultato della tesi in poche parole?

*Tesi: 7*

Il compilatore verifica ciò che i tipi esprimono: stati coerenti, assenza ed errori nelle firme, accesso esclusivo al modello, match completi. La logica applicativa resta al programmatore e ai test: l'intervallo delle durate, il calcolo del tempo, le transizioni e i messaggi. La progettazione decide quanto il programma si può testare. Il prezzo di queste garanzie è l'esplicitezza.

### E2. Quali svantaggi di Rust ha incontrato?

*Tesi: 6.4*

Il principale è il prezzo dell'esplicitezza. Devo definire i contratti nei tipi prima di comporre le operazioni. Se cambio un tipo, devo adeguare il codice che lo usa. Il compilatore però mi aiuta a trovare quei punti. L'inferenza dei tipi e l'operatore punto interrogativo riducono il codice da scrivere. Il mio programma è piccolo, quindi non posso dare un giudizio generale sulla produttività.

### E3. Perché non ha misurato le prestazioni?

*Tesi: 1*

Non era la domanda della tesi: la tesi riguarda che cosa garantisce il compilatore e che cosa resta ai test. Inoltre il timer passa quasi tutto il tempo ad aspettare un tasto, quindi le prestazioni non sono un problema per questo programma. Per un confronto serio servirebbe un programma diverso, con un carico di lavoro da misurare.

### E4. Come sarebbe la variante concorrente?

*Tesi: 7 · il canale è fuori dalla tesi*

Un thread separato leggerebbe gli eventi della tastiera e li invierebbe al ciclo principale, per esempio con un canale. Il ciclo resterebbe l'unico proprietario del modello. Il compilatore controllerebbe che i dati passati tra i thread siano condivisi in modo sicuro. Lì i vincoli dell'ownership inciderebbero di più sulla progettazione: per questo la propongo come sviluppo.

### E5. In concreto, che cosa resta al programmatore?

*Tesi: 4.1, 4.2 e 7 · nasce dalla slide 11*

Tre cose: scrivere la logica, scegliere i tipi e organizzare il programma. La logica è il calcolo del tempo, le transizioni e i messaggi di errore: i test la controllano, nei casi che ho scritto. Per i tipi, l'alternativa con i campi separati compilava, ma permetteva uno stato incoerente. Per l'organizzazione, ho scelto io di concentrare le transizioni in update.

## F. Domande personali (da adattare)

### F1. Perché ha scelto Rust?

*Da adattare: aggiungi il tuo motivo personale*

Volevo conoscere un linguaggio che segue una strada diversa da quelli studiati nel corso: molti controlli passano dall'esecuzione alla compilazione. Mi interessava vedere che cosa cambia in pratica, su un programma vero, e dove finiscono queste garanzie.

### F2. Che cosa è stato più difficile?

*Da adattare: è solo una proposta*

Progettare i tipi prima di scrivere le operazioni. Il compilatore mi obbliga a decidere presto che cosa può mancare, che cosa può fallire e chi può modificare il modello. All'inizio sembra un rallentamento. Poi però queste decisioni rendono il codice più chiaro, e anche più facile da testare.

### F3. Ha scritto i test prima del codice, con il Test-Driven Development?

*Da adattare: la prima frase dipende da come hai lavorato davvero*

[Sì / Non in modo rigoroso.] In ogni caso, ho progettato il codice per essere testato: update riceve il tempo come argomento, e il ciclo riceve le operazioni come parametri. È il legame tra progettazione e testing di cui parlo nelle conclusioni.
