# Versione precedente della presentazione

Versione a 13 slide, con la slide 8 sul pattern matching («Pattern matching: il
compilatore controlla tutti i casi»). È la versione del commit `6bafe17`, del
27 novembre 2026, salvata prima di togliere quella slide.

Contiene il discorso (`discorso.md`), le domande (`domande.md`), la presentazione
(`.pptx` e `.pdf`) e lo script che la genera (`build/`).

Per rigenerarla, con PowerPoint chiuso:

    cd presentazione/legacy/build
    npm install
    node genera.js
    pwsh -File esporta.ps1
