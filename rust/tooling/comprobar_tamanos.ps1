# Comprueba el límite de 300 líneas por archivo .rs (docs/migracion-rust.md §5.3).
# Los archivos que ya lo pasaban están en tamanos_permitidos.txt con su tamaño:
# pueden encoger, pero no crecer. Al partir uno, se quita de la lista o se baja
# su número con -Actualizar.
param(
    # Reescribe la lista con los tamaños actuales (solo tras partir archivos).
    [switch]$Actualizar
)

$ErrorActionPreference = 'Stop'
$LIMITE = 300
$raiz = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$lista = Join-Path $PSScriptRoot 'tamanos_permitidos.txt'

$tamanos = @{}
Get-ChildItem -LiteralPath (Join-Path $raiz 'crates') -Recurse -Filter *.rs | ForEach-Object {
    $relativa = $_.FullName.Substring($raiz.Length + 1).Replace('\', '/')
    $tamanos[$relativa] = @(Get-Content -LiteralPath $_.FullName).Count
}

$permitidos = @{}
if (Test-Path -LiteralPath $lista) {
    Get-Content -LiteralPath $lista -Encoding UTF8 | Where-Object { $_ -match '^\s*(\d+)\s+(\S+)' } | ForEach-Object {
        $permitidos[$Matches[2]] = [int]$Matches[1]
    }
}

if ($Actualizar) {
    $lineas = $tamanos.GetEnumerator() | Where-Object { $_.Value -gt $LIMITE -and $permitidos.ContainsKey($_.Key) } |
        Sort-Object Value -Descending | ForEach-Object { "$($_.Value) $($_.Key)" }
    $cabecera = '# Archivos que ya pasaban de 300 líneas: pueden encoger, no crecer.'
    [IO.File]::WriteAllLines($lista, [string[]](@($cabecera) + @($lineas)), (New-Object Text.UTF8Encoding $false))
    Write-Host "Lista actualizada: $(@($lineas).Count) archivos."
    exit 0
}

$fallos = foreach ($archivo in $tamanos.Keys | Sort-Object) {
    $n = $tamanos[$archivo]
    $tope = if ($permitidos.ContainsKey($archivo)) { [Math]::Max($LIMITE, $permitidos[$archivo]) } else { $LIMITE }
    if ($n -gt $tope) { "  $archivo tiene $n líneas (máximo $tope)" }
}
if ($fallos) {
    Write-Host 'Archivos demasiado largos:'
    $fallos | ForEach-Object { Write-Host $_ }
    Write-Host 'Pártelos en módulos más pequeños.'
    exit 1
}
Write-Host "Tamaños bien: $($tamanos.Count) archivos, $($permitidos.Count) heredados en la lista."
exit 0
