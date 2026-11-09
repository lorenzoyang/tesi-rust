- Rust, inventato e progettato per rendere tutti noi in grado di scrivere programmi da system level cioe' programmi di alta prestazione e nello stesso tempo sicuri, ma per essere alta prestazione per esempio quanto c++ devi appunto toglierti ovviamente GC, che potrebbe rallentare le prestazioni in momenti critici, ma senza GC Rust potrebbe finire in una complessita che ha C++ adesso, Rust ha scelto un'altro modo di realizzarlo con quindi una serie di concetti insieme"

- ogni variabile quando esce dallo scope viene rilasciato in modo automatico, cosi' non dimenticheremo piu' rilasciare la memoria allocata e possiamo integrare il rilascio delle risorse del sistemma in tale concetto.

- ma se pero' ci sono due variabili che puntano alla stessa allocazione? cioe' alla stessa zona di heap? cosa succede? viene rilasciata due volte quando escono dallo scope? double free? introduciamo quindi il concetto di proprieta'

- quindi poi il concetto di trasferimento, e poi il prestito.

- ecc. e tante altre, tutto questo per assicurarci di rilasciare esattamente una volta sola le risorse, non dimentarlo e ne' farlo per due volte o di piu'.

- si puo' parlare anche un po' di design e la sua filosofia, per esempio Zero-Cost Abstractions (iterator?), Safe by Default, Explicit Opt-in ed eventuali altre.

- un po' di macro ci puo' stare, soprattutto il piu usato come println! e vec!. Quello che avevo pensato era, questo tipo di macro e' stato introdotto per rendere il linguaggio estendibile, soprattutto, quando si ha bisogno di una sintassi o scorciatoia per una cosa verbosa o qualcosa invece di aggiugnere una nuova sintassi solo per questo caso particolare rovinando quindi anche il design e la coerenza diciamo possiamo usare macro per creare una nuova sintassi qui solo per questo caso particolare mantenendo la coerenza del linguaggio, per esempio con println!, che sarebbe molto piu comodo da usare se si puo passare un numero di parametri variabile, ma solo per questo edge case si introduce la sintassi del numero variabile di parametri sarebbe poco giusto ed e' qui che si puo entrare in gioco il macro.