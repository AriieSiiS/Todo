# Cierra todo-rust, lo vuelve a abrir (opcionalmente con la hora fijada) y espera.
# Sin redirigir la salida: si no, la consola que lo lanza se queda esperando.
param([string]$Reloj = "", [int]$Espera = 5)
Stop-Process -Name todo-rust -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500
$exe = Resolve-Path (Join-Path $PSScriptRoot "..\target\debug\todo-rust.exe")
[Environment]::SetEnvironmentVariable("TODO_RUST_RELOJ", $Reloj, "Process")
Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe)
Start-Sleep $Espera
$p = Get-Process todo-rust -ErrorAction SilentlyContinue | Select-Object -First 1
"lanzado: $($p.Id) reloj=$Reloj"
