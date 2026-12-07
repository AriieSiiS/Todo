# Instala Todo en Rust como la app de diario: compila la versión final, copia
# todo-rust.exe a su carpeta y hace que los accesos de la barra de tareas, el
# menú Inicio y el escritorio abran Rust (accesos.ps1). La app Flutter no se borra.
# Los recursos (fuentes, catálogo, guiones de copia) se leen del repositorio.
param(
    [string]$InstallDirectory = "$env:LOCALAPPDATA\Programs\Todo-rust",
    [switch]$SinCompilar,
    # Vuelve a abrir Todo al terminar.
    [switch]$Abrir
)

$ErrorActionPreference = 'Stop'
$raiz = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $SinCompilar) {
    & (Join-Path $PSScriptRoot 'comprobar_tamanos.ps1')
    if ($LASTEXITCODE -ne 0) { throw 'Hay archivos demasiado largos: no se instala.' }
    Push-Location $raiz
    try {
        cargo build --release -p todo-app -p todo-agente
        if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar la versión final.' }
    } finally { Pop-Location }
}
$origen = Join-Path $raiz 'target\release\todo-rust.exe'
if (-not (Test-Path -LiteralPath $origen -PathType Leaf)) { throw 'No está target\release\todo-rust.exe.' }

# Las dos apps escriben los mismos datos: ninguna puede quedar abierta.
foreach ($nombre in 'todo-rust', 'todo') {
    foreach ($proceso in @(Get-Process -Name $nombre -ErrorAction SilentlyContinue)) {
        # Primero se le pide cerrar, para que termine de guardar.
        [void]$proceso.CloseMainWindow()
        if (-not $proceso.WaitForExit(8000)) {
            Stop-Process -Id $proceso.Id -Force
            $proceso.WaitForExit()
        }
    }
}

New-Item -ItemType Directory -Path $InstallDirectory -Force | Out-Null
$destino = Join-Path $InstallDirectory 'todo-rust.exe'
Copy-Item -LiteralPath $origen -Destination $destino -Force
if ((Get-FileHash -LiteralPath $origen).Hash -ne (Get-FileHash -LiteralPath $destino).Hash) {
    throw 'Falló la verificación de todo-rust.exe.'
}

# Accesos con una tarea programada (ver accesos.ps1).
$registro = "$env:LOCALAPPDATA\Todo\accesos.log"
$guion = Join-Path $PSScriptRoot 'accesos.ps1'
$accion = New-ScheduledTaskAction -Execute 'conhost.exe' -Argument "--headless powershell.exe -NoProfile -ExecutionPolicy Bypass -Command `"& '$guion' -InstallDirectory '$InstallDirectory' *> '$registro'`""
Register-ScheduledTask -TaskName 'Todo - accesos' -Action $accion -Force | Out-Null
Start-ScheduledTask -TaskName 'Todo - accesos'
do { Start-Sleep -Milliseconds 500 } while ((Get-ScheduledTask -TaskName 'Todo - accesos').State -eq 'Running')
Unregister-ScheduledTask -TaskName 'Todo - accesos' -Confirm:$false
$cambiados = (Get-Content -LiteralPath $registro -ErrorAction SilentlyContinue) -join ' '
# El agente del Kindle va en la carpeta de Flutter: la tarea programada y la
# regla del cortafuegos apuntan a esa ruta. El de Dart queda como respaldo.
$agente = Join-Path $raiz 'target\release\todo_lan_agent.exe'
$destinoAgente = "$env:LOCALAPPDATA\Programs\Todo\todo_lan_agent.exe"
if ((Test-Path -LiteralPath $agente) -and (Test-Path -LiteralPath (Split-Path $destinoAgente))) {
    Stop-Process -Name 'todo_lan_agent' -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    $agenteDart = "$env:LOCALAPPDATA\Programs\Todo\todo_lan_agent.dart.exe"
    if ((Test-Path -LiteralPath $destinoAgente) -and -not (Test-Path -LiteralPath $agenteDart)) {
        Move-Item -LiteralPath $destinoAgente -Destination $agenteDart
    }
    Copy-Item -LiteralPath $agente -Destination $destinoAgente -Force
    # Con su tarea programada, para que no dependa de esta consola.
    Start-ScheduledTask -TaskName 'Todo - Android local' -ErrorAction SilentlyContinue
}
$version = (Get-Item -LiteralPath $destino).VersionInfo.ProductVersion
Write-Output "Todo $version instalado en $destino. $cambiados"
# Por el explorador, como si se abriera desde su acceso (y no como hija de
# esta consola).
if ($Abrir) { Start-Process -FilePath 'explorer.exe' -ArgumentList (Join-Path $InstallDirectory 'todo-rust.exe') }
