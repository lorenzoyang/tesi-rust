# Rifinitura con PowerPoint, da eseguire dopo `node genera.js`:
#   1. salva di nuovo il file .pptx incorporando i caratteri (Rockwell, Calibri,
#      Consolas), così la presentazione ha lo stesso aspetto anche su un PC che
#      non li ha installati;
#   2. esporta la copia PDF di riserva.
#
#   pwsh -File esporta.ps1
#
# Richiede Microsoft PowerPoint installato.
param(
    [string]$Deck = (Join-Path $PSScriptRoot '..\YangLorenzo_Presentazione.pptx')
)
$ErrorActionPreference = 'Stop'
$Deck = (Resolve-Path $Deck).Path
$Pdf = [IO.Path]::ChangeExtension($Deck, '.pdf')
# PowerPoint incorpora i caratteri soltanto quando salva in un file diverso da
# quello aperto: si salva una copia temporanea, che poi sostituisce l'originale.
$Copia = Join-Path ([IO.Path]::GetTempPath()) ('presentazione-{0}.pptx' -f [guid]::NewGuid().ToString('N'))

$pp = New-Object -ComObject PowerPoint.Application
# Se PowerPoint era già aperto con altri file, non va chiuso alla fine.
$avviatoDaQui = ($pp.Presentations.Count -eq 0)
try {
    # ReadOnly = msoTrue (-1), Untitled = msoFalse (0), WithWindow = msoFalse (0)
    $pres = $pp.Presentations.Open($Deck, -1, 0, 0)
    # 24 = ppSaveAsOpenXMLPresentation, -1 = msoTrue (incorpora i caratteri TrueType)
    $pres.SaveCopyAs($Copia, 24, -1)
    # 32 = ppSaveAsPDF
    $pres.SaveCopyAs($Pdf, 32)
    "slide: $($pres.Slides.Count)"
    $pres.Close()
}
finally {
    if ($avviatoDaQui) { $pp.Quit() }
    [void][Runtime.InteropServices.Marshal]::ReleaseComObject($pp)
}
Move-Item -LiteralPath $Copia -Destination $Deck -Force
Get-Item $Deck, $Pdf | ForEach-Object { '{0}  {1:N0} KB' -f $_.Name, ($_.Length / 1KB) }
