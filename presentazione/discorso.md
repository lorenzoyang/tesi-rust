# Discorso per la discussione di laurea

**Progettazione, sviluppo e testing in Rust: un caso di studio**
Candidato: Lorenzo Yang · Relatore: Prof. Lorenzo Bettini

- **Slide:** 14
- **Parole:** 2153 (circa 154 per slide)
- **Durata:** 17:57 a 120 parole al minuto, 19:34 a 110 parole al minuto
- **Punto di controllo:** all'inizio della slide 7 («Enum con dati: gli stati incoerenti non si possono scrivere») dovresti essere intorno al minuto 7:47

Come leggere questo file: ogni sezione corrisponde a una slide. La riga
«Inizio» indica il minuto in cui la slide dovrebbe cominciare, a 120 parole al
minuto. Le «Parole chiave» sono gli appigli per la memoria: se perdi il filo,
riparti da quelle. Lo stesso testo è nelle note del relatore del file
PowerPoint.

## 1. Copertina

**Inizio:** 0:00 · **Parole chiave:** titolo, relatore e ringraziamento, tre attività

Buongiorno a tutti.

Oggi presento la mia tesi, che ha come titolo «Progettazione, sviluppo e testing in Rust: un caso di studio». Il relatore è il professor Lorenzo Bettini, che ringrazio per avermi seguito.

Vi mostro che cosa cambia quando si progetta, si scrive e si verifica un programma in Rust.

## 2. Perché Rust: una terza strada per la memoria

**Inizio:** 0:26 · **Parole chiave:** C a mano, Java garbage collector, Rust regole, compilazione

Comincio dal motivo per cui Rust è interessante. Ogni programma usa memoria. La memoria allocata nello heap qualcuno deve liberarla quando non serve più.

In C la libera il programmatore, a mano. Un errore però è facile: la memoria può essere liberata due volte, oppure usata dopo il rilascio.

In Java se ne occupa il garbage collector, durante l'esecuzione. Il programmatore non deve pensarci. Però il garbage collector lavora mentre il programma gira, e può introdurre pause.

Rust sceglie una terza strada. Non ha un garbage collector, e non lascia il rilascio al solo programmatore. Usa un insieme di regole, chiamato ownership, che il compilatore verifica. Se una regola non è rispettata, il programma non viene compilato. Queste regole non hanno costi durante l'esecuzione.

Questa idea ritorna in tutto il linguaggio: molti controlli passano dall'esecuzione alla compilazione. Molte decisioni devono quindi essere scritte nei tipi, prima che il programma parta.

## 3. La domanda della tesi e il caso di studio

**Inizio:** 1:41 · **Parole chiave:** domanda, Pomodoro Timer, comandi, piccolo di proposito

Da qui nasce la domanda della mia tesi. Che cosa garantisce il compilatore? E che cosa resta al programmatore e ai test automatici? In altre parole: dove passa il confine?

Per rispondere ho sviluppato un caso di studio: un Pomodoro Timer. È un'applicazione per il terminale, con un'interfaccia testuale costruita con la libreria Ratatui. Alterna due fasi, la concentrazione e la pausa, con un conto alla rovescia.

Il tasto Spazio avvia, sospende e riprende il timer. Il tasto r lo azzera, il tasto q lo chiude. Un file di configurazione, controllato all'avvio, permette di cambiare le durate.

Il programma è piccolo di proposito, perché è lo strumento dell'analisi. Contiene però ciò che mi interessa: uno stato che cambia nel tempo, i comandi dell'utente e gli errori da segnalare.

Presento prima le funzionalità di Rust a confronto con Java, e dove le ho usate nel timer. Poi la progettazione, i test e le conclusioni.

## 4. Ownership: ogni valore ha un solo proprietario

**Inizio:** 2:57 · **Parole chiave:** un proprietario, move, non compila, main possiede

La prima funzionalità è l'ownership. In Rust ogni valore ha un proprietario, di solito una variabile. Il proprietario è uno solo alla volta. Quando il proprietario esce dal suo blocco di codice, il valore viene rilasciato automaticamente.

Guardiamo l'esempio. La variabile esse uno possiede una stringa. Con l'assegnazione, la proprietà passa a esse due. Questo passaggio si chiama move. Da quel momento esse uno non è più utilizzabile, e l'ultima riga non compila.

In Java la stessa assegnazione copia il riferimento. Le due variabili indicano lo stesso oggetto, e il garbage collector decide quando liberarlo.

In Rust invece il rilascio spetta a un solo proprietario. Così la memoria non può essere liberata due volte, e il momento del rilascio è prevedibile.

Nel mio progetto il timer appartiene alla variabile timer, dichiarata nella funzione main. Le altre funzioni lo ricevono soltanto in prestito. Vediamo subito che cosa significa.

## 5. Borrowing: molti lettori oppure un solo scrittore

**Inizio:** 4:11 · **Parole chiave:** prestito, lettori e scrittore, first e push, vecchia posizione, update e view, lifetime

Trasferire la proprietà a ogni utilizzo sarebbe scomodo. Per questo Rust permette di prestare un valore, senza cederne la proprietà. In inglese si chiama borrowing.

Il prestito condiviso, scritto con la e commerciale, permette solo di leggere. Il prestito mutabile, scritto e commerciale mut, permette anche di modificare. La regola è questa: nello stesso momento possono esistere molti lettori, oppure un solo scrittore.

Vediamo la regola con un esempio classico. La variabile first prende in prestito il primo elemento del vettore: è un lettore. Subito dopo chiamo push, che aggiunge un elemento. Push modifica il vettore, quindi richiede un prestito mutabile: è uno scrittore. Però first serve ancora nell'ultima riga, quindi il suo prestito non è finito. Ci sarebbero un lettore e uno scrittore nello stesso momento. Per questo il compilatore rifiuta il programma.

Il compilatore non sa come il vettore gestisca la memoria: applica soltanto la regola. Eppure, in questo modo, evita un errore reale. Quando il vettore cresce, può spostare i suoi elementi in un'altra zona di memoria. A quel punto first punterebbe ancora alla vecchia posizione, che non è più valida. Grazie alla regola, questo errore viene fermato già in compilazione.

Nel mio progetto la regola è visibile nelle firme. La funzione update riceve il timer con un prestito mutabile, perché lo modifica. La funzione view lo riceve con un prestito condiviso, perché lo legge soltanto.

Infine, ogni prestito ha una durata, detta lifetime. Il compilatore controlla che un riferimento non sia usato dopo il rilascio del valore.

## 6. Option e Result: assenza ed errori nelle firme

**Inizio:** 6:16 · **Parole chiave:** null, Option, Result, punto interrogativo

Passo a due situazioni comuni: un valore che manca e un'operazione che fallisce.

In Java un riferimento può essere null. Il tipo non lo dice, e l'errore arriva in esecuzione, con una NullPointerException. In Rust un riferimento non può mai essere nullo. Se un valore può mancare, il tipo lo dichiara: si chiama Option. Un Option contiene un valore, Some, oppure niente, None. Per usare il valore devo considerare anche il caso None.

Nel timer, la funzione che traduce un tasto in un comando restituisce un Option, perché non tutti i tasti sono comandi.

Passiamo agli errori. In Java un'eccezione unchecked non compare nella firma, anche quando l'errore è previsto. In Rust un errore previsto si rappresenta con un Result: successo, Ok, oppure errore, Err. L'errore è un valore normale e compare nella firma. L'operatore punto interrogativo lo propaga al chiamante in modo visibile. Gli errori non recuperabili, invece, provocano un panic, che non compare nella firma.

Nel timer, la funzione che crea la configurazione restituisce un Result. Se i minuti sono fuori dall'intervallo, restituisce un errore e il programma non parte.

## 7. Enum con dati: gli stati incoerenti non si possono scrivere

**Inizio:** 7:47 · **Parole chiave:** costanti in Java, dati nella variante, alternativa fragile, non rappresentabile

Veniamo agli enum. In Java un enum è un insieme fisso di costanti: ogni costante è un unico oggetto. In Rust ogni variante può contenere dati propri, diversi da quelli delle altre, e può rappresentare molti valori distinti.

Vediamo lo stato del timer: pronto, in esecuzione, sospeso oppure completato. Quando è in esecuzione servono due dati: il tempo residuo e l'istante dell'ultimo aggiornamento. Quando è sospeso serve solo il tempo residuo. Negli altri due stati non serve nessun dato. Con un enum scrivo esattamente questo: i dati stanno dentro la variante a cui appartengono.

Pensiamo all'alternativa: un campo per lo stato, più alcuni campi che possono mancare. In quel modo potrei creare un timer in esecuzione senza quell'istante. Sarebbe uno stato incoerente, e lo scoprirei solo a runtime.

Con l'enum questa combinazione non si può nemmeno scrivere. Per costruire la variante Running, il compilatore chiede sempre entrambi i dati. Lo stato incoerente non è rappresentabile.

## 8. Pattern matching: il compilatore controlla tutti i casi

**Inizio:** 9:05 · **Parole chiave:** match, estrae i dati, esaustivo, trattino basso

Un enum si usa insieme al pattern matching, con il costrutto match. Il match confronta un valore con un pattern per ogni variante, e ne estrae i dati.

Qui vedete che cosa succede quando l'utente preme Spazio. Se il timer è pronto, parte. Se è in esecuzione, viene sospeso, e il match estrae il tempo residuo per conservarlo. Se è sospeso, riprende. Se è completato, avvia l'altra fase.

Il match deve essere esaustivo, cioè deve coprire tutti i casi. Se domani aggiungo un quinto stato, questo codice non compila più. Il compilatore mi indica i punti da aggiornare. C'è un'eccezione: un ramo generico, scritto con il trattino basso, copre anche i casi futuri.

Anche Java, dalla versione ventuno, offre uno strumento simile, con le interfacce sealed e lo switch. In Java è un'aggiunta recente. In Rust è il meccanismo di base: anche Option e Result sono enum.

Il compilatore verifica la presenza di tutti i casi. Non verifica che ogni ramo faccia la cosa giusta: questo resta ai test.

## 9. Trait: più di un'interfaccia

**Inizio:** 10:29 · **Parole chiave:** blocco separato, derive, generici specializzati, dyn

Chiudo la parte sul linguaggio con i trait. Un trait definisce i metodi che un tipo deve offrire. Il ruolo ricorda le interfacce di Java, ma ci sono tre differenze.

La prima: l'implementazione è un blocco separato dalla definizione del tipo. In Rust posso implementare un trait anche per un tipo che esiste già, con alcune regole di coerenza. In Java una classe elenca le sue interfacce nella dichiarazione. Nel timer, per esempio, implemento il trait Display della libreria standard per il tipo degli errori di configurazione. Così main può stampare il messaggio.

La seconda: alcuni trait si implementano in automatico con l'attributo derive. Il compilatore genera il codice per il confronto, la copia o la stampa di debug.

La terza riguarda i generici. In Java i tipi generici vengono cancellati in compilazione. In Rust il compilatore genera una versione specializzata del codice per ogni tipo concreto. Le chiamate sono risolte in compilazione, senza costi aggiuntivi in esecuzione: è un'astrazione a costo zero. Nel timer, il ciclo applicativo, che vedremo tra poco, riceve le sue operazioni in questo modo. Quando il tipo è noto solo in esecuzione, si usa la parola chiave dyn.

## 10. L'architettura: modello, aggiornamento, vista

**Inizio:** 12:06 · **Parole chiave:** tre ruoli, ciclo, prestito mutabile, scelta di progetto

Passo ora alla progettazione del timer. L'applicazione segue un adattamento della Elm Architecture, che distingue tre ruoli. Il modello contiene lo stato: è il tipo Timer. La funzione di aggiornamento, update, concentra tutte le transizioni dello stato. La vista, view, disegna l'interfaccia a partire dallo stato.

Il ciclo è sempre lo stesso. Il programma aspetta un tasto, al massimo per cento millisecondi. Traduce il tasto in un messaggio. Senza un comando, il messaggio è Tick, che aggiorna soltanto il tempo. Poi chiama update, e infine ridisegna la vista.

Nella Elm Architecture originale l'aggiornamento produce un nuovo modello. Qui update modifica quello esistente, con il prestito mutabile. È una scelta di progetto: Rust non la impone.

## 11. Test integrati nel linguaggio

**Inizio:** 13:03 · **Parole chiave:** cargo test, unitari, documentazione, integrazione

Il compilatore però non verifica la logica del timer: servono i test automatici. In Rust il supporto ai test è integrato nel linguaggio, senza un framework esterno. Un solo comando, cargo test, esegue tre tipi di test.

I test unitari stanno accanto al codice che verificano. Controllano per esempio le regole del timer.

I test della documentazione sono gli esempi scritti nella documentazione del codice. Cargo li compila e li esegue, così gli esempi restano corretti.

I test di integrazione usano la libreria dall'esterno. Un test, invece, avvia l'eseguibile vero con una configurazione sbagliata, e controlla il codice di uscita e il messaggio di errore.

I test però verificano solo i casi che ho scritto: non dimostrano la correttezza generale del programma.

## 12. Progettare per il test: un minuto senza attese

**Inizio:** 14:04 · **Parole chiave:** tempo come argomento, tre operazioni, linea del tempo, buffer di Ratatui

Un timer dipende dal tempo e dal terminale. Come si verifica senza aspettare venticinque minuti? La risposta sta nella progettazione.

Prima scelta: la funzione update non legge l'orologio. Riceve l'istante corrente come argomento: nel programma reale viene dall'orologio, nei test lo costruisco a mano.

Seconda scelta: il ciclo applicativo riceve come parametri tre operazioni: leggere un evento, leggere l'orologio e disegnare. Sono funzioni passate come valori, per esempio closure. Nel test le sostituisco con eventi e istanti già pronti, e il disegno salva una copia del modello da controllare.

Guardiamo la linea del tempo del test. Qui la fase dura un minuto. All'istante zero premo Spazio e il timer parte. A dieci secondi restano cinquanta secondi. A sessanta secondi il timer è completato. A sessantuno premo q e il ciclo termina. Il test simula un minuto intero senza nessuna attesa reale.

Anche la vista si verifica senza terminale: Ratatui disegna in un buffer in memoria, e il test ne controlla il contenuto.

## 13. Il confine: compilatore e test

**Inizio:** 15:25 · **Parole chiave:** ciò che i tipi esprimono, intervallo, logica applicativa, parti diverse

Torno ora alla domanda iniziale: dove passa il confine?

Da una parte c'è ciò che il compilatore verifica, cioè ciò che i tipi esprimono. Un timer in esecuzione senza l'istante dell'ultimo aggiornamento non è rappresentabile. L'assenza di un valore e gli errori previsti compaiono nelle firme. La modifica del modello richiede un accesso esclusivo. Ogni match deve coprire tutti i casi.

Dall'altra parte c'è ciò che i tipi non esprimono. Il tipo intero non impone l'intervallo da uno a centottanta minuti: lo controlla il codice, a runtime. Il calcolo del tempo residuo, le transizioni e i messaggi di errore possono essere sbagliati anche se il programma compila. Tutto questo dipende dalla logica applicativa, ed è affidato ai test.

Restano al programmatore anche le decisioni di progetto, per esempio dove concentrare le transizioni. In sintesi, compilatore e test non sono alternativi: coprono parti diverse del programma.

## 14. Conclusioni e sviluppi futuri

**Inizio:** 16:38 · **Parole chiave:** esplicitezza, firme, piccolo e sequenziale, variante concorrente

Concludo con tre osservazioni.

La prima riguarda il prezzo di queste garanzie, che è l'esplicitezza. I contratti vanno scritti nei tipi prima di comporre le operazioni. Se cambio un tipo, devo adeguare il codice che lo usa.

La seconda: progettazione e testing si sono rivelati strettamente legati. Le scelte che rendono il timer verificabile sono visibili nelle firme delle funzioni.

La terza riguarda i limiti. Il programma è piccolo e sequenziale, e le regole di prestito non hanno richiesto accorgimenti particolari. Il timer non richiede codice unsafe, quindi la tesi ne parla solo brevemente. Non ho misurato le prestazioni.

Uno sviluppo naturale è una variante concorrente del timer, per esempio con la lettura degli eventi in un thread separato. Lì i vincoli dell'ownership incidono di più sulla progettazione. Resta anche da misurare la copertura dei test.

In una frase: Rust offre molte garanzie già in compilazione, in cambio di esplicitezza, ma non sostituisce i test.

Grazie per l'attenzione.
