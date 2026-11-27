# Abre la app en Rust, entra en una sección de la barra lateral y la captura.
# Uso: .\tooling\ver.ps1 -Y 363 -Salida target\x.png   (Y de la sección)
param(
    [int]$Y = 189,
    [string]$Salida = "target\ver.png",
    [string]$Reloj = "2026-11-27T12:00:00"
)
$ErrorActionPreference = "Stop"
$raiz = Split-Path $PSScriptRoot -Parent
Set-Location $raiz
& "$PSScriptRoot\lanzar.ps1" -Reloj $Reloj -Espera 5 | Out-Null
& "$PSScriptRoot\raton.ps1" -Accion clic -X 110 -Y $Y
Start-Sleep -Seconds 2
& "$PSScriptRoot\raton.ps1" -Accion mover -X 1900 -Y 1060
Start-Sleep -Milliseconds 500
& "$PSScriptRoot\captura.ps1" -Proceso todo-rust -Salida (Join-Path $raiz $Salida)
