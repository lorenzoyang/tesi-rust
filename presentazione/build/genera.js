// Genera ../YangLorenzo_Presentazione.pptx.
//
//   cd presentazione/build
//   npm install
//   node genera.js
//
// Il discorso è letto da ../discorso.md (sezioni «## N. Titolo») e copiato nelle
// note del relatore. ATTENZIONE: lo script riscrive il file .pptx da zero; le
// modifiche fatte a mano in PowerPoint vanno perse se lo si riesegue.
const fs = require("fs");
const path = require("path");
const pptxgen = require("pptxgenjs");
const JSZip = require("jszip");

const QUI = __dirname;
const USCITA = process.argv[2] || path.join(QUI, "..", "YangLorenzo_Presentazione.pptx");
const DISCORSO = path.join(QUI, "..", "discorso.md");
const immagine = (nome) => path.join(QUI, "assets", nome);

// ---------------------------------------------------------------------------
// Tema: un solo colore di accento (arancione ruggine) su fondo bianco.
// ---------------------------------------------------------------------------
const TEMA = {
  name: "Tesi Rust",
  headFontFace: "Rockwell",
  bodyFontFace: "Calibri",
  colors: {
    dk1: "2B2623", // testo
    lt1: "FFFFFF", // fondo
    dk2: "26211F", // riquadri di codice
    lt2: "F5F2EF", // riquadri chiari
    accent1: "B7410E", // ruggine: l'unico accento
    accent2: "E8A27C", // ruggine chiaro: parole chiave nel codice
    accent3: "6B6460", // testo secondario
    accent4: "A8A099", // commenti nel codice
    accent5: "DDD6D0", // linee sottili
    accent6: "F3EEE9", // testo del codice
    hlink: "B7410E",
    folHlink: "6B6460",
  },
};
const MONO = "Consolas";
const TITOLI = "+mj-lt"; // il carattere dei titoli definito nel tema

const pres = new pptxgen();
pres.layout = "LAYOUT_WIDE"; // 13,33 x 7,5 pollici
pres.theme = { headFontFace: TEMA.headFontFace, bodyFontFace: TEMA.bodyFontFace };
pres.title = "Progettazione, sviluppo e testing in Rust: un caso di studio";
pres.subject = "Presentazione della tesi di laurea";
pres.author = "Lorenzo Yang";
pres.company = "Università degli Studi di Firenze";

const C = pres.SchemeColor;
const TESTO = C.text1;
const SCURO = C.text2;
const BIANCO = C.background1;
const CHIARO = C.background2;
const ACCENTO = C.accent1;
const GRIGIO = C.accent3;

const X0 = 0.6; // margine sinistro
const LARGH = 12.13; // larghezza utile
const Y0 = 2.15; // inizio del contenuto

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------
pres.defineSlideMaster({
  title: "copertina",
  objects: [
    { placeholder: { options: { name: "etichetta", type: "body", x: X0, y: 2.45, w: LARGH, h: 0.35, fontFace: MONO, fontSize: 14, color: ACCENTO, margin: 0, valign: "middle" }, text: "// etichetta" } },
    { placeholder: { options: { name: "title", type: "title", x: X0, y: 2.85, w: LARGH, h: 0.95, fontSize: 38, color: TESTO, margin: 0, align: "left", valign: "middle" }, text: "Titolo della tesi" } },
    { placeholder: { options: { name: "sottotitolo", type: "body", x: X0, y: 3.8, w: LARGH, h: 0.6, fontFace: TITOLI, fontSize: 26, color: ACCENTO, margin: 0, valign: "middle" }, text: "Sottotitolo" } },
  ],
});

pres.defineSlideMaster({
  title: "contenuto",
  objects: [
    { placeholder: { options: { name: "etichetta", type: "body", x: X0, y: 0.42, w: 9, h: 0.3, fontFace: MONO, fontSize: 12, color: ACCENTO, margin: 0, valign: "middle" }, text: "// sezione" } },
    { placeholder: { options: { name: "title", type: "title", x: X0, y: 0.72, w: LARGH, h: 0.7, fontSize: 28, color: TESTO, margin: 0, align: "left", valign: "middle" }, text: "Titolo della slide" } },
    { placeholder: { options: { name: "messaggio", type: "body", x: X0, y: 1.42, w: LARGH, h: 0.42, fontSize: 18, color: GRIGIO, margin: 0, valign: "middle" }, text: "Il messaggio della slide in una frase" } },
  ],
  slideNumber: { x: 12.0, y: 6.95, w: 0.73, h: 0.3, fontSize: 11, color: TEMA.colors.accent3, align: "right" },
});

// ---------------------------------------------------------------------------
// Discorso -> note del relatore
// ---------------------------------------------------------------------------
function leggiDiscorso() {
  const testo = fs.readFileSync(DISCORSO, "utf8").replace(/\r\n/g, "\n");
  const note = {};
  for (const m of testo.matchAll(/^## (\d+)\. .+\n([\s\S]*?)(?=^## \d+\. |(?![\s\S]))/gm)) {
    // Nelle note va soltanto il testo da pronunciare: la riga «Inizio» con le
    // parole chiave resta in discorso.md.
    const righe = m[2].trim().split("\n");
    note[Number(m[1])] = righe.filter((r) => !r.startsWith("**Inizio:**")).join("\n").trim();
  }
  return note;
}
const NOTE = leggiDiscorso();

// ---------------------------------------------------------------------------
// Mattoni
// ---------------------------------------------------------------------------

// Testo con `codice` in linea: restituisce i frammenti di un paragrafo.
function frammenti(testo, base) {
  return testo
    .split(/(`[^`]+`)/)
    .filter((p) => p !== "")
    .map((p) =>
      p.startsWith("`")
        ? { text: p.slice(1, -1), options: { ...base, fontFace: MONO, fontSize: (base.fontSize || 18) - 1 } }
        : { text: p, options: { ...base } }
    );
}

// Più paragrafi: le opzioni di paragrafo (elenco puntato, spaziatura) vanno
// soltanto sul primo frammento, l'interruzione di riga sull'ultimo.
function paragrafi(voci, base, para) {
  const out = [];
  voci.forEach((voce, i) => {
    const pezzi = frammenti(voce, base);
    Object.assign(pezzi[0].options, para ? JSON.parse(JSON.stringify(para)) : {});
    if (i < voci.length - 1) pezzi[pezzi.length - 1].options.breakLine = true;
    out.push(...pezzi);
  });
  return out;
}

function scrivi(slide, testo, o) {
  const base = { fontSize: o.fontSize || 18, color: o.color || TESTO, lang: "it-IT" };
  if (o.bold) base.bold = true;
  if (o.fontFace) base.fontFace = o.fontFace;
  const contenuto = Array.isArray(testo) ? paragrafi(testo, base, o.para) : frammenti(testo, base);
  const opzioni = { isTextBox: true, margin: 0, valign: "top", ...o };
  delete opzioni.para;
  delete opzioni.bold;
  slide.addText(contenuto, opzioni);
}

function elenco(slide, voci, o) {
  scrivi(slide, voci, { ...o, para: { bullet: { indent: 16 }, paraSpaceAfter: o.spazio === undefined ? 9 : o.spazio } });
}

function scheda(slide, { x, y, w, h, colore = CHIARO, nome }) {
  slide.addShape(pres.ShapeType.roundRect, { x, y, w, h, rectRadius: 0.07, fill: { color: colore }, objectName: nome });
}

const PAROLE_CHIAVE = new Set([
  "let", "mut", "fn", "enum", "struct", "impl", "for", "match", "pub", "use", "if", "else",
  "return", "while", "dyn", "trait", "in",
]);

// Una riga di codice -> frammenti colorati. Gli spazi diventano spazi non
// separabili: il codice non va a capo e i rientri sono conservati.
function evidenzia(riga, chiaro, grassetto = false) {
  const normale = chiaro ? C.accent6 : TESTO;
  const chiave = chiaro ? C.accent2 : ACCENTO;
  const commento = chiaro ? C.accent4 : GRIGIO;
  const pezzi = riga.split(/(\/\/.*$|\/\*.*?\*\/|"(?:[^"\\]|\\.)*"|\b[A-Za-z_][A-Za-z0-9_]*\b)/).filter((p) => p !== "");
  const out = [];
  for (const p of pezzi) {
    const colore = p.startsWith("//") || p.startsWith("/*") ? commento : PAROLE_CHIAVE.has(p) ? chiave : normale;
    const testo = p.replace(/ /g, " ");
    const ultimo = out[out.length - 1];
    if (ultimo && ultimo.options.color === colore) ultimo.text += testo;
    else out.push({ text: testo, options: grassetto && colore !== commento ? { color: colore, bold: true } : { color: colore } });
  }
  if (out.length === 0) out.push({ text: " ", options: { color: normale } });
  return out;
}

function righeDiCodice(righe, chiaro, grassetto = false) {
  const out = [];
  righe.forEach((riga, i) => {
    const pezzi = evidenzia(riga, chiaro, grassetto);
    if (i < righe.length - 1) pezzi[pezzi.length - 1].options.breakLine = true;
    out.push(...pezzi);
  });
  return out;
}

const INTERLINEA = 1.12;
const altezzaRiga = (corpo) => (corpo * 1.17 * INTERLINEA) / 72;
const altezzaCodice = (nRighe, corpo = 15) => 0.48 + nRighe * altezzaRiga(corpo);

// Riquadro scuro di codice, tipo terminale. Restituisce l'altezza usata.
function codice(slide, { x, y, w, righe, etichetta, corpo = 15 }) {
  const h = altezzaCodice(righe.length, corpo);
  slide.addShape(pres.ShapeType.roundRect, { x, y, w, h, rectRadius: 0.07, fill: { color: SCURO }, objectName: `Riquadro codice ${etichetta || ""}`.trim() });
  slide.addText(righeDiCodice(righe, true), {
    x: x + 0.25, y: y + 0.24, w: w - 0.5, h: h - 0.48,
    fontFace: MONO, fontSize: corpo, color: C.accent6, lineSpacingMultiple: INTERLINEA,
    margin: 0, valign: "top", isTextBox: true, objectName: `Codice ${etichetta || ""}`.trim(),
  });
  if (etichetta) {
    slide.addText(etichetta, {
      x: x + w - 2.75, y: y + 0.07, w: 2.55, h: 0.22, align: "right", valign: "middle",
      fontFace: MONO, fontSize: 10, color: C.accent4, margin: 0, isTextBox: true,
    });
  }
  return h;
}

// Esito della compilazione sotto un riquadro di codice.
// Le etichette descrivono sempre il codice del riquadro sopra:
//   "errore"  NON COMPILA, rosso ruggine: il compilatore rifiuta il codice;
//   "ma"      COMPILA, MA, grigio con contorno: il compilatore lo accetta,
//             ma il problema resta (in esecuzione o nella logica);
//   "compila" COMPILA, verde: il codice è corretto.
// Il verde compare soltanto qui, come colore con un significato preciso.
const VERDE = "3D7A4F";
const ESITI = {
  errore: { testo: "NON COMPILA", larg: 1.42, fondo: ACCENTO, colore: BIANCO },
  ma: { testo: "COMPILA, MA", larg: 1.42, fondo: BIANCO, colore: GRIGIO, bordo: GRIGIO },
  compila: { testo: "COMPILA", larg: 1.02, fondo: VERDE, colore: BIANCO },
};
function esito(slide, { x, y, w, tipo, testo }) {
  const e = ESITI[tipo];
  if (!e) throw new Error(`esito sconosciuto: ${tipo}`);
  const larg = e.larg;
  const forma = {
    shape: pres.ShapeType.roundRect, x, y, w: larg, h: 0.3, rectRadius: 0.15,
    fill: { color: e.fondo },
    color: e.colore, bold: true, fontSize: 10.5, charSpacing: 1,
    align: "center", valign: "middle", margin: 0, lang: "it-IT",
  };
  if (e.bordo) forma.line = { color: e.bordo, width: 1 };
  slide.addText(e.testo, forma);
  scrivi(slide, testo, { x: x + larg + 0.15, y, w: w - larg - 0.15, h: 0.3, fontSize: 14.5, valign: "middle" });
}

// Riquadro chiaro «nel timer»: codice reale del progetto, con una nota sotto
// oppure con i commenti nel codice stesso (slide 4 e 5).
function nelTimer(slide, { x, y, w, h, righe, nota, corpo = 14 }) {
  scheda(slide, { x, y, w, h, nome: "Riquadro nel timer" });
  slide.addText("// nel timer", { x: x + 0.22, y: y + 0.14, w: w - 0.44, h: 0.25, fontFace: MONO, fontSize: 11.5, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
  const hCodice = righe.length * altezzaRiga(corpo);
  slide.addText(righeDiCodice(righe, false, true), {
    x: x + 0.22, y: y + 0.47, w: w - 0.44, h: hCodice,
    fontFace: MONO, fontSize: corpo, color: TESTO, lineSpacingMultiple: INTERLINEA,
    margin: 0, valign: "top", isTextBox: true,
  });
  if (nota) scrivi(slide, nota, { x: x + 0.22, y: y + 0.55 + hCodice, w: w - 0.44, h: h - 0.65 - hCodice, fontSize: 15, color: GRIGIO });
}

// Slide 4 e 5: tre fasce nell'ordine del discorso. In alto il concetto, al
// centro due riquadri affiancati con i testi sotto alla stessa altezza (nella 4
// Rust e Java, nella 5 il codice e la memoria), in fondo il riquadro «nel
// timer» a tutta larghezza, nella stessa posizione in entrambe.
const Y_CONFRONTO = 3.25;
const Y_NEL_TIMER = 5.5;
const H_NEL_TIMER = 1.22;
const W_COLONNA = (LARGH - 0.21) / 2; // 5,96: come le colonne della slide 6

// Fascia del concetto: una scheda chiara a tutta larghezza, divisa in colonne.
// Ogni voce ha un titolo (in monospazio color ruggine se `mono`) e una riga di testo.
function concetto(slide, { y = Y0, h = 0.85, voci }) {
  scheda(slide, { x: X0, y, w: LARGH, h, nome: "Scheda concetto" });
  const margine = 0.3;
  const wCol = (LARGH - 2 * margine) / voci.length;
  voci.forEach((v, i) => {
    const x = X0 + margine + i * wCol;
    const w = wCol - 0.25;
    if (v.mono) {
      slide.addText(v.titolo, { x, y: y + 0.12, w, h: 0.34, fontFace: MONO, fontSize: 18, bold: true, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    } else {
      scrivi(slide, v.titolo, { x, y: y + 0.12, w, h: 0.34, fontSize: 17, bold: true, valign: "middle" });
    }
    scrivi(slide, v.testo, { x, y: y + 0.46, w, h: 0.3, fontSize: 15.5, color: GRIGIO, valign: "middle" });
  });
}

// Fascia del confronto: due riquadri di codice affiancati, ciascuno con il suo esito.
function confronto(slide, colonne) {
  colonne.forEach((c, i) => {
    const x = X0 + i * (W_COLONNA + 0.21);
    const h = codice(slide, { x, y: Y_CONFRONTO, w: W_COLONNA, etichetta: c.etichetta, righe: c.righe });
    esito(slide, { x, y: Y_CONFRONTO + h + 0.1, w: W_COLONNA, tipo: c.tipo, testo: c.testo });
  });
}

function freccia(slide, { x, y, w = 0, h = 0, flipH = false, flipV = false, punta = true, colore = GRIGIO }) {
  const line = { color: colore, width: 1.5 };
  if (punta) line.endArrowType = "triangle";
  slide.addShape(pres.ShapeType.line, { x, y, w, h, flipH, flipV, line });
}

let numero = 0;
function nuovaSlide({ sezione, etichetta, titolo, messaggio }) {
  numero += 1;
  const slide = pres.addSlide({ masterName: "contenuto", sectionTitle: sezione });
  slide.addText(etichetta, { placeholder: "etichetta" });
  slide.addText(titolo, { placeholder: "title" });
  slide.addText(messaggio, { placeholder: "messaggio" });
  slide.addNotes(NOTE[numero] || "");
  return slide;
}

// ---------------------------------------------------------------------------
// 1. Copertina
// ---------------------------------------------------------------------------
pres.addSection({ title: "Apertura" });
{
  numero += 1;
  const s = pres.addSlide({ masterName: "copertina", sectionTitle: "Apertura" });
  s.addImage({ path: immagine("unifi.png"), x: X0, y: 0.6, w: 2.27, h: 1.1, altText: "Logo dell'Università degli Studi di Firenze" });
  s.addImage({ path: immagine("rust-logo.png"), x: 11.53, y: 0.55, w: 1.2, h: 1.2, altText: "Logo del linguaggio Rust" });
  s.addText("// tesi di laurea · corso di laurea in informatica", { placeholder: "etichetta" });
  s.addText("Progettazione, sviluppo e testing in Rust", { placeholder: "title" });
  s.addText("Un caso di studio", { placeholder: "sottotitolo" });
  const dati = [
    ["Candidato", "Lorenzo Yang"],
    ["Relatore", "Prof. Lorenzo Bettini"],
    ["Anno Accademico", "2025–2026"],
  ];
  dati.forEach(([voce, valore], i) => {
    const x = X0 + i * 4.1;
    scrivi(s, voce, { x, y: 5.45, w: 3.9, h: 0.3, fontSize: 13, color: GRIGIO, valign: "middle" });
    scrivi(s, valore, { x, y: 5.78, w: 3.9, h: 0.42, fontSize: 20, valign: "middle" });
  });
  s.addNotes(NOTE[1] || "");
}

// ---------------------------------------------------------------------------
// 2. Perché Rust: una terza strada per la memoria
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Apertura",
    etichetta: "// perché rust",
    titolo: "Perché Rust: una terza strada per la memoria",
    messaggio: "Chi libera la memoria quando non serve più?",
  });
  const colonne = [
    { nome: "C", come: "Rilascio manuale", righe: ["Decide il programmatore.", "Errori possibili: doppio rilascio, uso dopo il rilascio."] },
    { nome: "Java", come: "Garbage collector", righe: ["Decide il garbage collector, durante l'esecuzione.", "Lavoro aggiuntivo e possibili pause."] },
    { nome: "Rust", come: "Ownership", righe: ["Regole verificate dal compilatore.", "Regola violata: il programma non compila. Nessun costo in esecuzione."], scuro: true },
  ];
  const w = 3.91;
  colonne.forEach((c, i) => {
    const x = X0 + i * (w + 0.2);
    scheda(s, { x, y: Y0, w, h: 3.3, colore: c.scuro ? SCURO : CHIARO, nome: `Scheda ${c.nome}` });
    scrivi(s, c.nome, { x: x + 0.3, y: Y0 + 0.25, w: w - 0.6, h: 0.55, fontFace: TITOLI, fontSize: 28, color: c.scuro ? C.accent2 : TESTO, valign: "middle" });
    scrivi(s, c.come, { x: x + 0.3, y: Y0 + 0.9, w: w - 0.6, h: 0.4, fontSize: 19, bold: true, color: c.scuro ? BIANCO : TESTO, valign: "middle" });
    scrivi(s, c.righe, { x: x + 0.3, y: Y0 + 1.45, w: w - 0.6, h: 1.7, fontSize: 17, color: c.scuro ? C.accent6 : TESTO, para: { paraSpaceAfter: 8 } });
  });
  scrivi(s, "L'idea che ritorna in tutto il linguaggio: i controlli passano dall'esecuzione alla compilazione.", {
    x: X0, y: 5.8, w: LARGH, h: 0.5, fontFace: TITOLI, fontSize: 19, valign: "middle",
  });
}

// ---------------------------------------------------------------------------
// 3. La domanda della tesi e il caso di studio
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Apertura",
    etichetta: "// la domanda",
    titolo: "La domanda della tesi e il caso di studio",
    messaggio: "Un programma piccolo, per osservare dove passa il confine.",
  });
  scheda(s, { x: X0, y: Y0, w: LARGH, h: 1.25, nome: "Scheda domanda" });
  scrivi(s, ["Che cosa garantisce il compilatore?", "Che cosa resta al programmatore e ai test automatici?"], {
    x: X0 + 0.3, y: Y0 + 0.17, w: LARGH - 0.6, h: 0.95, fontFace: TITOLI, fontSize: 21, para: { paraSpaceAfter: 4 },
  });
  elenco(s, [
    "Pomodoro Timer: un'applicazione per il terminale, con interfaccia testuale costruita con Ratatui.",
    "Due fasi, concentrazione e pausa, con un conto alla rovescia.",
    "Comandi: Spazio avvia, sospende e riprende; `r` azzera; `q` esce.",
    "File di configurazione opzionale, controllato all'avvio.",
  ], { x: X0, y: 3.75, w: 5.55, h: 2.9, fontSize: 18 });
  const wImg = 6.2;
  s.addImage({ path: immagine("timer.png"), x: 6.53, y: 3.72, w: wImg, h: (wImg * 640) / 1650, altText: "Schermata del Pomodoro Timer all'avvio" });
  scrivi(s, "Il Pomodoro Timer all'avvio, nella fase di concentrazione.", { x: 6.64, y: 6.2, w: wImg - 0.11, h: 0.3, fontSize: 13, color: GRIGIO, valign: "middle" });
}

// ---------------------------------------------------------------------------
// 4. Ownership
// ---------------------------------------------------------------------------
pres.addSection({ title: "Il linguaggio" });
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 1 di 6",
    titolo: "Ownership: ogni valore ha un solo proprietario",
    messaggio: "Il rilascio spetta a un solo proprietario: è automatico e prevedibile.",
  });
  concetto(s, { voci: [
    { titolo: "Un solo proprietario", testo: "ogni valore ne ha uno alla volta" },
    { titolo: "Rilascio a fine blocco", testo: "senza garbage collector" },
    { titolo: "Assegnazione = move", testo: "la proprietà passa a `s2`" },
  ] });
  confronto(s, [
    {
      etichetta: "Rust",
      righe: [
        'let s1 = String::from("ciao");',
        "let s2 = s1;       // la proprietà passa a s2",
        'println!("{s1}");  // errore: s1 non è valida',
      ],
      tipo: "errore",
      testo: "`error[E0382]`: uso dopo il trasferimento",
    },
    {
      etichetta: "Java",
      righe: [
        'String s1 = "ciao";',
        "String s2 = s1;         // copia il riferimento",
        "System.out.println(s1); // valido",
      ],
      tipo: "compila",
      testo: "lo libera il garbage collector",
    },
  ]);
  nelTimer(s, {
    x: X0, y: Y_NEL_TIMER, w: LARGH, h: H_NEL_TIMER,
    righe: [
      "let mut timer = Timer::new(config);   // il timer appartiene alla variabile timer",
      "match tui::run(&mut timer) { .. }     // le altre funzioni lo ricevono in prestito",
    ],
  });
}

// ---------------------------------------------------------------------------
// 5. Borrowing
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 2 di 6",
    titolo: "Borrowing: molti lettori oppure un solo scrittore",
    messaggio: "Un valore si può prestare: in lettura a molti, in scrittura a uno solo.",
  });
  concetto(s, { voci: [
    { titolo: "&T", mono: true, testo: "prestito condiviso: molti lettori" },
    { titolo: "&mut T", mono: true, testo: "prestito mutabile: un solo scrittore" },
    { titolo: "'a", mono: true, testo: "lifetime: non dura più del valore" },
  ] });
  // A sinistra il codice con il suo esito. A destra, alla stessa altezza, che
  // cosa succederebbe in memoria se il compilatore accettasse il codice: è
  // un'ipotesi, quindi un commento e non un'etichetta di esito.
  const hCodice = codice(s, {
    x: X0, y: Y_CONFRONTO, w: W_COLONNA, etichetta: "Rust",
    righe: [
      "let mut v = vec![1, 2, 3];",
      "let first = &v[0];    // lettore",
      "v.push(4);            // scrittore: errore",
      'println!("{first}");  // ancora in uso',
    ],
  });
  const yEsito = Y_CONFRONTO + hCodice + 0.1;
  esito(s, { x: X0, y: yEsito, w: W_COLONNA, tipo: "errore", testo: "`error[E0502]`: due prestiti in conflitto" });

  const xM = X0 + W_COLONNA + 0.21;
  scheda(s, { x: xM, y: Y_CONFRONTO, w: W_COLONNA, h: hCodice, nome: "Scheda memoria" });
  s.addText("// se il programma compilasse", { x: xM + 0.25, y: Y_CONFRONTO + 0.14, w: W_COLONNA - 0.5, h: 0.25, fontFace: MONO, fontSize: 11.5, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
  const hCella = 0.38;
  const wCella = 0.45;
  const xCelle = xM + 1.65;
  const xNota = xCelle + 4 * wCella + 0.18;
  [
    { nome: "first", celle: ["1", "2", "3"], nota: "vecchia posizione", vecchia: true, y: Y_CONFRONTO + 0.52 },
    { nome: "v", celle: ["1", "2", "3", "4"], nota: "nuova posizione", vecchia: false, y: Y_CONFRONTO + 1.04 },
  ].forEach((r) => {
    s.addText(r.nome, { x: xM + 0.25, y: r.y, w: 0.62, h: hCella, fontFace: MONO, fontSize: 15, bold: true, color: TESTO, margin: 0, valign: "middle", isTextBox: true });
    freccia(s, { x: xM + 0.95, y: r.y + hCella / 2, w: 0.6, colore: r.vecchia ? ACCENTO : GRIGIO });
    // La vecchia posizione è già rilasciata: contorno tratteggiato e testo grigio.
    r.celle.forEach((c, j) => {
      s.addText(c, {
        shape: pres.ShapeType.rect, x: xCelle + j * wCella, y: r.y, w: wCella, h: hCella,
        fill: { color: BIANCO }, line: { color: r.vecchia ? GRIGIO : TESTO, width: 1, dashType: r.vecchia ? "dash" : "solid" },
        fontFace: MONO, fontSize: 14, color: r.vecchia ? GRIGIO : TESTO, align: "center", valign: "middle", margin: 0,
        objectName: `Cella ${r.nome} ${j}`,
      });
    });
    scrivi(s, r.nota, { x: xNota, y: r.y, w: xM + W_COLONNA - 0.25 - xNota, h: hCella, fontSize: 14, color: r.vecchia ? ACCENTO : GRIGIO, valign: "middle" });
  });
  scrivi(s, "`first` punterebbe a memoria non più valida", { x: xM, y: yEsito, w: W_COLONNA, h: 0.3, fontSize: 14.5, valign: "middle" });
  nelTimer(s, {
    x: X0, y: Y_NEL_TIMER, w: LARGH, h: H_NEL_TIMER,
    righe: [
      "fn update(timer: &mut Timer, ..)   // prestito mutabile: modifica il timer",
      "fn view(timer: &Timer, ..)         // prestito condiviso: lo legge soltanto",
    ],
  });
}

// ---------------------------------------------------------------------------
// 6. Option e Result
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 3 di 6",
    titolo: "Option e Result: assenza ed errori nelle firme",
    messaggio: "Ciò che può mancare o fallire in modo previsto è dichiarato nel tipo restituito.",
  });
  const w = 5.96;
  const colonne = [
    {
      titolo: "Un valore può mancare",
      java: "In Java: `null`, con `NullPointerException` in esecuzione.",
      righe: ["enum Option<T> {", "    Some(T),  // c'è un valore", "    None,     // non c'è", "}"],
      firma: ["fn message_from_event(event: Event)", "    -> Option<Message>"],
      nota: "Non tutti i tasti sono comandi: per un tasto non previsto il risultato è `None`.",
    },
    {
      titolo: "Un'operazione può fallire",
      java: "In Java: un'eccezione unchecked non compare nella firma.",
      righe: ["enum Result<T, E> {", "    Ok(T),    // successo", "    Err(E),   // errore", "}"],
      firma: ["fn new(focus_minutes: i64, break_minutes: i64)", "    -> Result<Self, ConfigError>"],
      nota: "Minuti fuori da 1–180: `Err`, e il programma non parte. L'operatore `?` propaga l'errore al chiamante.",
    },
  ];
  colonne.forEach((c, i) => {
    const x = X0 + i * (w + 0.21);
    scrivi(s, c.titolo, { x, y: Y0, w, h: 0.4, fontFace: TITOLI, fontSize: 20, valign: "middle" });
    scrivi(s, c.java, { x, y: Y0 + 0.43, w, h: 0.35, fontSize: 16, color: GRIGIO, valign: "middle" });
    const h = codice(s, { x, y: Y0 + 0.92, w, etichetta: "Rust", righe: c.righe });
    nelTimer(s, { x, y: Y0 + 0.92 + h + 0.18, w, h: 1.85, righe: c.firma, nota: c.nota });
  });
}

// ---------------------------------------------------------------------------
// 7. Enum con dati
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 4 di 6",
    titolo: "Enum con dati: gli stati incoerenti non si possono scrivere",
    messaggio: "I dati stanno dentro la variante a cui appartengono.",
  });
  concetto(s, { voci: [
    { titolo: "In Java", testo: "un `enum` elenca costanti" },
    { titolo: "In Rust", testo: "ogni variante porta i propri dati" },
    { titolo: "Nel timer", testo: "`Running` richiede entrambi i dati" },
  ] });
  // Stesso tentativo nei due riquadri: un timer in esecuzione senza istante.
  confronto(s, [
    {
      etichetta: "Rust · nel timer",
      righe: [
        "enum TimerState {",
        "    Ready,",
        "    Running { remaining: Duration,",
        "              last_update: Instant },",
        "    Paused { remaining: Duration },",
        "    Completed,",
        "}",
        "// Running senza last_update",
        "let s = TimerState::Running { remaining };",
      ],
      tipo: "errore",
      testo: "`error[E0063]`: manca il campo `last_update`",
    },
    {
      etichetta: "Rust · alternativa",
      righe: [
        "// campi che possono mancare",
        "struct Timer {",
        "    state: StateKind,",
        "    remaining: Option<Duration>,",
        "    last_update: Option<Instant>,",
        "}",
        "// in esecuzione, ma senza istante",
        "let t = Timer { state: StateKind::Running,",
        "    remaining: None, last_update: None };",
      ],
      tipo: "ma",
      testo: "lo stato è incoerente",
    },
  ]);
}

// ---------------------------------------------------------------------------
// 8. Pattern matching
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 5 di 6",
    titolo: "Pattern matching: il compilatore controlla tutti i casi",
    messaggio: "Dimenticare un caso è un errore di compilazione.",
  });
  const wSx = 7.5;
  const h = codice(s, { x: X0, y: Y0, w: wSx, etichetta: "Rust · tasto Spazio", righe: [
    "timer.state = match timer.state {",
    "    TimerState::Ready => /* avvia la fase */,",
    "    TimerState::Running { remaining, .. } => {",
    "        TimerState::Paused { remaining }",
    "    }",
    "    TimerState::Paused { remaining } => {",
    "        TimerState::Running { remaining, last_update: now }",
    "    }",
    "    TimerState::Completed => /* avvia l'altra fase */,",
    "};",
  ] });
  // Ipotesi, non esito del codice mostrato: un commento, non un'etichetta.
  s.addText("// se aggiungo uno stato e non lo gestisco: error[E0004]", { x: X0, y: Y0 + h + 0.1, w: wSx, h: 0.3, fontFace: MONO, fontSize: 14, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });

  const xDx = 8.35;
  const wDx = 4.38;
  // Punti distribuiti in modo uniforme dalla prima all'ultima riga del codice.
  const voci = [
    "Il `match` estrae i dati della variante.",
    "Deve coprire tutti i casi: è esaustivo.",
    "Un ramo `_` copre anche i casi futuri.",
    "Java 21: interfacce `sealed` e `switch`.",
  ];
  const hVoce = 0.36;
  const yPrima = Y0 + 0.24;
  const passo = (h - 0.48 - hVoce) / (voci.length - 1);
  voci.forEach((voce, i) => elenco(s, [voce], { x: xDx, y: yPrima + i * passo, w: wDx, h: hVoce, fontSize: 18, spazio: 0 }));
  scheda(s, { x: X0, y: 6.02, w: LARGH, h: 0.7, nome: "Scheda confine" });
  scrivi(s, "Il compilatore verifica che i casi ci siano tutti. Che ogni ramo sia corretto lo verificano i test.", {
    x: X0 + 0.3, y: 6.02, w: LARGH - 0.6, h: 0.7, fontSize: 17, valign: "middle",
  });
}

// ---------------------------------------------------------------------------
// 9. Trait
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il linguaggio",
    etichetta: "// il linguaggio · 6 di 6",
    titolo: "Trait: più di un'interfaccia",
    messaggio: "Il ruolo ricorda le interfacce di Java, con tre differenze.",
  });
  const righe = [
    {
      titolo: "Implementazione separata dal tipo",
      testo: "Java: la classe dichiara `implements`. Rust: un blocco `impl` a parte, anche per un tipo già esistente.",
      codice: ["impl fmt::Display for ConfigError {", "    // il messaggio di errore per l'utente", "}"],
    },
    {
      titolo: "Codice generato con derive",
      testo: "Confronto, copia e stampa di debug: li scrive il compilatore.",
      codice: ["#[derive(Debug, Clone, Copy, PartialEq, Eq)]", "pub enum TimerState { .. }"],
    },
    {
      titolo: "Generici specializzati in compilazione",
      testo: "Java cancella i tipi generici. Rust genera una versione per ogni tipo: astrazione a costo zero. `dyn` se il tipo è noto solo in esecuzione.",
      codice: ["fn run_loop(.., mut now: impl FnMut() -> Instant, ..)", "// una versione per ogni tipo concreto"],
    },
  ];
  const wSx = 5.05;
  const xDx = 5.85;
  const wDx = LARGH - (xDx - X0);
  righe.forEach((r, i) => {
    const y = Y0 + i * 1.56;
    s.addText(String(i + 1), { x: X0, y, w: 0.4, h: 0.42, bold: true, fontSize: 22, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    scrivi(s, r.titolo, { x: X0 + 0.42, y, w: wSx - 0.42, h: 0.42, fontFace: TITOLI, fontSize: 18, valign: "middle" });
    scrivi(s, r.testo, { x: X0 + 0.42, y: y + 0.46, w: wSx - 0.42, h: 0.95, fontSize: 15.5 });
    codice(s, { x: xDx, y, w: wDx, righe: r.codice, etichetta: i === 0 ? "Rust · nel timer" : undefined });
  });
}

// ---------------------------------------------------------------------------
// 10. L'architettura
// ---------------------------------------------------------------------------
pres.addSection({ title: "Il caso di studio" });
{
  const s = nuovaSlide({
    sezione: "Il caso di studio",
    etichetta: "// il caso di studio · progettazione",
    titolo: "L'architettura: modello, aggiornamento, vista",
    messaggio: "Un adattamento della Elm Architecture, con tre ruoli distinti.",
  });
  const yF = 2.75;
  const hF = 0.9;
  const wF = 2.45;
  const passi = [
    { nome: "Evento", sotto: "un tasto, o 100 ms di attesa" },
    { nome: "Messaggio", sotto: "il comando da eseguire" },
    { nome: "update", sotto: "aggiorna il modello", mono: true },
    { nome: "view", sotto: "disegna l'interfaccia", mono: true },
  ];
  const xF = (i) => X0 + i * (wF + 0.777);
  passi.forEach((p, i) => {
    scheda(s, { x: xF(i), y: yF, w: wF, h: hF, nome: `Passo ${p.nome}` });
    s.addText(p.nome, { x: xF(i) + 0.15, y: yF + 0.1, w: wF - 0.3, h: 0.4, fontFace: p.mono ? MONO : undefined, fontSize: p.mono ? 18 : 19, bold: true, color: TESTO, margin: 0, align: "center", valign: "middle", isTextBox: true, lang: "it-IT" });
    s.addText(p.sotto, { x: xF(i) + 0.1, y: yF + 0.5, w: wF - 0.2, h: 0.3, fontSize: 13.5, color: GRIGIO, margin: 0, align: "center", valign: "middle", isTextBox: true, lang: "it-IT" });
    if (i < passi.length - 1) freccia(s, { x: xF(i) + wF + 0.1, y: yF + hF / 2, w: 0.577 });
  });
  // Ritorno: dalla vista di nuovo alla lettura dell'evento.
  const yR = 2.33;
  const xA = xF(3) + wF / 2;
  const xB = xF(0) + wF / 2;
  freccia(s, { x: xA, y: yR, h: yF - yR, punta: false });
  freccia(s, { x: xB, y: yR, w: xA - xB, punta: false });
  freccia(s, { x: xB, y: yR, h: yF - yR - 0.04 });
  s.addText("il ciclo si ripete", { x: 5.6, y: yR - 0.3, w: 2.2, h: 0.26, fontSize: 13, color: GRIGIO, margin: 0, align: "center", valign: "middle", isTextBox: true, lang: "it-IT" });

  // Il modello, prestato alle due funzioni.
  const xM = xF(2);
  const wM = xF(3) + wF - xM;
  const yM = 4.65;
  scheda(s, { x: xM, y: yM, w: wM, h: 0.95, colore: SCURO, nome: "Modello Timer" });
  s.addText("Timer", { x: xM + 0.3, y: yM + 0.1, w: 1.6, h: 0.75, fontFace: MONO, fontSize: 21, bold: true, color: C.accent2, margin: 0, valign: "middle", isTextBox: true });
  scrivi(s, "il modello: lo possiede `main`, che lo presta alle due funzioni", { x: xM + 1.8, y: yM + 0.1, w: wM - 2.05, h: 0.75, fontSize: 15, color: C.accent6, valign: "middle" });
  const xU = xF(2) + wF / 2;
  const xV = xF(3) + wF / 2;
  freccia(s, { x: xU, y: yF + hF + 0.05, h: yM - yF - hF - 0.05, flipV: true, colore: ACCENTO });
  freccia(s, { x: xV, y: yF + hF + 0.05, h: yM - yF - hF - 0.05, flipV: true, colore: ACCENTO });
  [[xU, "&mut Timer", "accesso esclusivo"], [xV, "&Timer", "sola lettura"]].forEach(([x, tipo, nota]) => {
    s.addText(tipo, { x: x - 2.2, y: 3.78, w: 2.05, h: 0.32, fontFace: MONO, fontSize: 15, bold: true, color: ACCENTO, margin: 0, align: "right", valign: "middle", isTextBox: true });
    s.addText(nota, { x: x - 2.2, y: 4.1, w: 2.05, h: 0.28, fontSize: 13.5, color: GRIGIO, margin: 0, align: "right", valign: "middle", isTextBox: true, lang: "it-IT" });
  });

  elenco(s, [
    "Modello: `Timer` contiene lo stato.",
    "Aggiornamento: `update` concentra le transizioni.",
    "Vista: `view` disegna a partire dallo stato.",
  ], { x: X0, y: 4.2, w: 5.55, h: 1.7, fontSize: 17, spazio: 7 });
  scrivi(s, "Adattamento: `update` modifica il modello esistente, invece di crearne uno nuovo. È una scelta di progetto: Rust non la impone.", {
    x: X0, y: 5.95, w: LARGH, h: 0.7, fontSize: 16, color: GRIGIO,
  });
}

// ---------------------------------------------------------------------------
// 11. Test integrati nel linguaggio
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il caso di studio",
    etichetta: "// il caso di studio · testing",
    titolo: "Test integrati nel linguaggio",
    messaggio: "Il compilatore non verifica la logica del timer: servono i test.",
  });
  s.addShape(pres.ShapeType.roundRect, { x: X0, y: Y0, w: 2.75, h: 0.62, rectRadius: 0.07, fill: { color: SCURO }, objectName: "Riquadro comando" });
  s.addText([{ text: "$ ", options: { color: C.accent4 } }, { text: "cargo test", options: { color: C.accent6 } }], {
    x: X0 + 0.25, y: Y0, w: 2.3, h: 0.62, fontFace: MONO, fontSize: 18, margin: 0, valign: "middle", isTextBox: true,
  });
  scrivi(s, "Un solo comando esegue tre tipi di test, senza un framework esterno.", { x: X0 + 3.0, y: Y0, w: LARGH - 3.0, h: 0.62, fontSize: 18, valign: "middle" });

  const tipi = [
    { titolo: "Test unitari", dove: "#[cfg(test)] mod tests", testo: ["Stanno accanto al codice che verificano.", "Nel timer: le regole delle transizioni, il ciclo, la vista."] },
    { titolo: "Test della documentazione", dove: "/// esempi nei commenti", testo: ["Gli esempi della documentazione sono compilati ed eseguiti.", "Nel timer: l'esempio d'uso di `update`."] },
    { titolo: "Test di integrazione", dove: "tests/*.rs", testo: ["Usano la libreria dall'esterno.", "Nel timer: l'avvio dell'eseguibile con una configurazione errata."] },
  ];
  const w = 3.91;
  const yC = 3.05;
  tipi.forEach((t, i) => {
    const x = X0 + i * (w + 0.2);
    scheda(s, { x, y: yC, w, h: 2.7, nome: `Scheda ${t.titolo}` });
    scrivi(s, t.titolo, { x: x + 0.28, y: yC + 0.2, w: w - 0.56, h: 0.42, fontFace: TITOLI, fontSize: 19, valign: "middle" });
    s.addText(t.dove, { x: x + 0.28, y: yC + 0.66, w: w - 0.56, h: 0.28, fontFace: MONO, fontSize: 12.5, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    scrivi(s, t.testo, { x: x + 0.28, y: yC + 1.1, w: w - 0.56, h: 1.7, fontSize: 16, para: { paraSpaceAfter: 7 } });
  });
  scrivi(s, "I test verificano i casi scritti: non dimostrano la correttezza generale del programma.", {
    x: X0, y: 5.98, w: LARGH, h: 0.4, fontSize: 16, color: GRIGIO, valign: "middle",
  });
}

// ---------------------------------------------------------------------------
// 12. Progettare per il test
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Il caso di studio",
    etichetta: "// il caso di studio · testing",
    titolo: "Progettare per il test: un minuto senza attese",
    messaggio: "Il tempo e il terminale entrano come parametri: nei test si sostituiscono.",
  });
  const wSx = 5.6;
  const intestazione = (n, testo, y) => {
    s.addText(String(n), { x: X0, y, w: 0.35, h: 0.38, bold: true, fontSize: 21, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    scrivi(s, testo, { x: X0 + 0.38, y, w: wSx - 0.38, h: 0.38, fontFace: TITOLI, fontSize: 18, valign: "middle" });
  };
  intestazione(1, "Il tempo è un argomento", Y0);
  codice(s, { x: X0, y: Y0 + 0.46, w: wSx, righe: ["update(&mut timer, Message::Tick, now)"] });
  intestazione(2, "Il ciclo riceve tre operazioni", Y0 + 1.42);
  scrivi(s, "Sono funzioni passate come valori, per esempio closure: lo stesso ciclo vale per il programma reale e per il test.", {
    x: X0 + 0.38, y: Y0 + 1.84, w: wSx - 0.38, h: 0.75, fontSize: 15.5,
  });

  const bordo = { type: "solid", pt: 0.75, color: TEMA.colors.accent5 };
  const testa = (t) => ({ text: t, options: { bold: true, fontSize: 14, color: TESTO, fill: { color: TEMA.colors.lt2 } } });
  const mono = (t) => ({ text: t, options: { fontFace: MONO, fontSize: 14, bold: true, color: ACCENTO } });
  const cella = (t) => ({ text: t, options: { fontSize: 15, color: TESTO } });
  const cellaCodice = (t) => ({ text: t, options: { fontFace: MONO, fontSize: 14, color: TESTO } });
  s.addTable(
    [
      [testa("Parametro del ciclo"), testa("Programma reale"), testa("Test")],
      [mono("read_event"), cella("tastiera"), cella("eventi già pronti")],
      [mono("now"), cellaCodice("Instant::now"), cella("istanti costruiti")],
      [mono("draw"), cella("terminale"), cella("copie del modello")],
    ],
    { x: 6.6, y: Y0, w: 6.13, colW: [2.03, 2.05, 2.05], rowH: 0.52, border: bordo, valign: "middle", margin: [4, 9, 4, 9], lang: "it-IT" }
  );

  // Linea del tempo del test del ciclo.
  s.addText("// il test del ciclo: un minuto simulato", { x: X0, y: 4.58, w: 8, h: 0.28, fontFace: MONO, fontSize: 12, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
  const yL = 5.58; // linea del tempo un po' più in alto, per lasciare spazio alla riga sulla vista
  freccia(s, { x: X0 + 0.3, y: yL, w: LARGH - 0.6, colore: C.accent5 });
  const tappe = [
    { t: "0 s", evento: "Spazio", effetto: "il timer parte" },
    { t: "10 s", evento: "nessun evento", effetto: "restano 50 secondi" },
    { t: "60 s", evento: "nessun evento", effetto: "completato" },
    { t: "61 s", evento: "q", effetto: "il ciclo termina" },
  ];
  tappe.forEach((p, i) => {
    const cx = X0 + 1.5 + i * 3.0;
    s.addShape(pres.ShapeType.ellipse, { x: cx - 0.09, y: yL - 0.09, w: 0.18, h: 0.18, fill: { color: ACCENTO }, objectName: `Tappa ${p.t}` });
    s.addText(p.t, { x: cx - 1.3, y: yL - 0.62, w: 2.6, h: 0.45, bold: true, fontSize: 21, color: TESTO, margin: 0, align: "center", valign: "middle", isTextBox: true });
    s.addText(p.evento, { x: cx - 1.3, y: yL + 0.17, w: 2.6, h: 0.28, fontFace: MONO, fontSize: 13, color: ACCENTO, margin: 0, align: "center", valign: "middle", isTextBox: true });
    s.addText(p.effetto, { x: cx - 1.3, y: yL + 0.46, w: 2.6, h: 0.32, fontSize: 16, color: TESTO, margin: 0, align: "center", valign: "middle", isTextBox: true, lang: "it-IT" });
  });
  scrivi(s, "Anche la vista si verifica senza terminale: Ratatui disegna in un buffer in memoria, e il test ne controlla il contenuto.", {
    x: X0, y: 6.54, w: LARGH, h: 0.36, fontSize: 16, color: GRIGIO, valign: "middle",
  });
}

// ---------------------------------------------------------------------------
// 13. Il confine
// ---------------------------------------------------------------------------
pres.addSection({ title: "Risultati" });
{
  const s = nuovaSlide({
    sezione: "Risultati",
    etichetta: "// risultati",
    titolo: "Il confine: compilatore e test",
    messaggio: "Il compilatore verifica ciò che i tipi esprimono; il resto è affidato ai test.",
  });
  const w = 5.96;
  const lati = [
    {
      titolo: "Lo verifica il compilatore", sotto: "// ciò che i tipi esprimono", scuro: true,
      voci: ["Stati incoerenti non rappresentabili: `enum`", "Assenza ed errori nelle firme: `Option`, `Result`", "Modifica del modello con accesso esclusivo: `&mut`", "Tutti i casi coperti: `match`"],
    },
    {
      titolo: "Resta alla logica e ai test", sotto: "// ciò che i tipi non esprimono", scuro: false,
      voci: ["Intervallo delle durate: da 1 a 180 minuti", "Calcolo del tempo residuo", "Correttezza delle transizioni", "Contenuto dei messaggi di errore"],
    },
  ];
  lati.forEach((l, i) => {
    const x = X0 + i * (w + 0.21);
    scheda(s, { x, y: Y0, w, h: 3.6, colore: l.scuro ? SCURO : CHIARO, nome: `Scheda ${l.titolo}` });
    scrivi(s, l.titolo, { x: x + 0.32, y: Y0 + 0.25, w: w - 0.64, h: 0.48, fontFace: TITOLI, fontSize: 22, color: l.scuro ? BIANCO : TESTO, valign: "middle" });
    s.addText(l.sotto, { x: x + 0.32, y: Y0 + 0.76, w: w - 0.64, h: 0.28, fontFace: MONO, fontSize: 12, color: l.scuro ? C.accent2 : ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    elenco(s, l.voci, { x: x + 0.32, y: Y0 + 1.25, w: w - 0.64, h: 2.2, fontSize: 17, color: l.scuro ? C.accent6 : TESTO, spazio: 8 });
  });
  scrivi(s, "Compilatore e test non sono alternativi: coprono parti diverse del programma.", {
    x: X0, y: 6.0, w: LARGH, h: 0.5, fontFace: TITOLI, fontSize: 19, valign: "middle",
  });
}

// ---------------------------------------------------------------------------
// 14. Conclusioni
// ---------------------------------------------------------------------------
{
  const s = nuovaSlide({
    sezione: "Risultati",
    etichetta: "// conclusioni",
    titolo: "Conclusioni e sviluppi futuri",
    messaggio: "Garanzie in cambio di esplicitezza, entro i limiti di un programma piccolo.",
  });
  const blocchi = [
    { titolo: "Il prezzo: l'esplicitezza", testo: ["I contratti si scrivono nei tipi, prima di comporre le operazioni.", "Cambiare un tipo richiede di adeguare il codice che lo usa."] },
    { titolo: "Progettazione e testing", testo: ["Sono legati: le scelte che rendono il timer verificabile sono visibili nelle firme.", "Il tempo è un argomento; le operazioni del ciclo sono parametri."] },
    { titolo: "Limiti e sviluppi futuri", testo: ["Il programma è piccolo e sequenziale.", "Sviluppo naturale: una variante concorrente; misurare la copertura dei test."] },
  ];
  const w = 3.91;
  blocchi.forEach((b, i) => {
    const x = X0 + i * (w + 0.2);
    scheda(s, { x, y: Y0, w, h: 3.0, nome: `Scheda ${b.titolo}` });
    s.addText(String(i + 1), { x: x + 0.28, y: Y0 + 0.2, w: 0.4, h: 0.45, bold: true, fontSize: 24, color: ACCENTO, margin: 0, valign: "middle", isTextBox: true });
    scrivi(s, b.titolo, { x: x + 0.28, y: Y0 + 0.68, w: w - 0.56, h: 0.42, fontFace: TITOLI, fontSize: 18.5, valign: "middle" });
    scrivi(s, b.testo, { x: x + 0.28, y: Y0 + 1.22, w: w - 0.56, h: 1.65, fontSize: 16, para: { paraSpaceAfter: 7 } });
  });
  scrivi(s, "Grazie per l'attenzione", { x: X0, y: 5.6, w: LARGH, h: 0.6, fontFace: TITOLI, fontSize: 28, color: ACCENTO, valign: "middle" });
  scrivi(s, "Lorenzo Yang · Progettazione, sviluppo e testing in Rust: un caso di studio", { x: X0, y: 6.22, w: LARGH, h: 0.3, fontSize: 13, color: GRIGIO, valign: "middle" });
}

// ---------------------------------------------------------------------------
// Rifinitura del file: colori del tema, paragrafi validi, note a capoversi.
// ---------------------------------------------------------------------------
const xml = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

async function rifinisci(file) {
  const zip = await JSZip.loadAsync(fs.readFileSync(file));

  // 1. pptxgenjs scrive i caratteri del tema ma non i colori.
  const parteTema = "ppt/theme/theme1.xml";
  const schema =
    `<a:clrScheme name="${xml(TEMA.name)}">` +
    Object.entries(TEMA.colors).map(([k, v]) => `<a:${k}><a:srgbClr val="${v}"/></a:${k}>`).join("") +
    "</a:clrScheme>";
  let tema = await zip.file(parteTema).async("string");
  tema = tema
    .replace(/<a:clrScheme\b[\s\S]*?<\/a:clrScheme>/, () => schema)
    .replace(/(<a:(?:theme|fontScheme)\b[^>]*?\bname=")[^"]*"/g, (_, testa) => `${testa}${xml(TEMA.name)}"`);
  if (!tema.includes(schema)) throw new Error("schema dei colori non trovato nel tema");
  zip.file(parteTema, tema);

  for (const nome of Object.keys(zip.files)) {
    if (!nome.endsWith(".xml")) continue;
    let testo = await zip.file(nome).async("string");
    const originale = testo;

    // Un colore del tema passato dove serve un esadecimale produce XML non valido.
    const errato = testo.match(/<a:srgbClr val="((?![0-9A-Fa-f]{6}")[^"]*)"/);
    if (errato) throw new Error(`${nome}: colore non esadecimale «${errato[1]}»`);

    // 2. In un paragrafo con più frammenti pptxgenjs ripete <a:pPr> prima di
    //    ogni frammento: ne è ammesso uno solo, all'inizio.
    if (/^ppt\/(slides|slideLayouts|slideMasters)\//.test(nome)) {
      testo = testo.replace(/<a:p>[\s\S]*?<\/a:p>/g, (p) => {
        let visto = false;
        return p.replace(/<a:pPr\b[^>]*?(?:\/>|>[\s\S]*?<\/a:pPr>)/g, (pPr) => {
          if (visto) return "";
          visto = true;
          return pPr;
        });
      });
    }

    // 3. Le note arrivano in un unico frammento con gli a capo dentro:
    //    un paragrafo per ogni riga, in italiano.
    if (/^ppt\/notesSlides\/notesSlide\d+\.xml$/.test(nome)) {
      testo = testo.replace(
        /<a:p><a:r><a:rPr lang="en-US" dirty="0"\/><a:t>([\s\S]*?)<\/a:t><\/a:r><a:endParaRPr lang="en-US" dirty="0"\/><\/a:p>/,
        (_, note) =>
          note
            .split(/\r?\n/)
            .map((riga) => (riga.trim() === "" ? '<a:p><a:endParaRPr lang="it-IT" dirty="0"/></a:p>' : `<a:p><a:r><a:rPr lang="it-IT" dirty="0"/><a:t>${riga}</a:t></a:r></a:p>`))
            .join("")
      );
    }
    if (testo !== originale) zip.file(nome, testo);
  }

  // Le voci di cartella nello ZIP non sono parti del documento.
  for (const nome of Object.keys(zip.files)) if (zip.files[nome].dir) delete zip.files[nome];
  fs.writeFileSync(file, await zip.generateAsync({ type: "nodebuffer", compression: "DEFLATE" }));
}

(async () => {
  const mancanti = [];
  for (let n = 1; n <= numero; n++) if (!NOTE[n]) mancanti.push(n);
  if (mancanti.length) throw new Error(`discorso.md: manca il testo delle slide ${mancanti.join(", ")}`);
  await pres.writeFile({ fileName: USCITA });
  await rifinisci(USCITA);
  console.log(`${numero} slide scritte in ${USCITA}`);
})().catch((e) => {
  console.error(`Errore: ${e.message}`);
  process.exit(1);
});
