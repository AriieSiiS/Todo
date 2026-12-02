# Instala Todo en Rust como la app de diario: compila la versión final, copia
# todo-rust.exe a su carpeta y hace que los accesos de la barra de tareas, el
# menú Inicio y el escritorio abran Rust. La app Flutter no se borra: sus
# accesos originales se guardan la primera vez en %LOCALAPPDATA%\Todo\accesos_flutter
# y queda un acceso «Todo Flutter (respaldo)» en el menú Inicio.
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

$flutter = "$env:LOCALAPPDATA\Programs\Todo\todo.exe"
$respaldo = "$env:LOCALAPPDATA\Todo\accesos_flutter"
$shell = New-Object -ComObject WScript.Shell
$carpetas = @(
    "$env:APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar",
    "$env:APPDATA\Microsoft\Windows\Start Menu\Programs",
    [Environment]::GetFolderPath('Desktop')
)
$accesos = foreach ($carpeta in $carpetas) {
    Get-ChildItem -LiteralPath $carpeta -Filter '*.lnk' -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike '*respaldo*' -and $shell.CreateShortcut($_.FullName).TargetPath -in @($flutter, $destino) }
}
$cambiados = 0
foreach ($archivo in $accesos) {
    if (-not (Test-Path -LiteralPath $respaldo)) { New-Item -ItemType Directory -Path $respaldo -Force | Out-Null }
    $copia = Join-Path $respaldo (($archivo.FullName -replace '[:\\]', '_'))
    if (-not (Test-Path -LiteralPath $copia)) { Copy-Item -LiteralPath $archivo.FullName -Destination $copia }
    $acceso = $shell.CreateShortcut($archivo.FullName)
    $acceso.TargetPath = $destino
    $acceso.WorkingDirectory = $InstallDirectory
    $acceso.IconLocation = "$destino,0"
    $acceso.Arguments = ''
    $acceso.Description = 'Todo'
    $acceso.Save()
    $cambiados++
}
# Siempre hay un acceso en el menú Inicio (búsqueda de Windows).
$inicio = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Todo.lnk"
if (-not (Test-Path -LiteralPath $inicio)) {
    $acceso = $shell.CreateShortcut($inicio)
    $acceso.TargetPath = $destino; $acceso.WorkingDirectory = $InstallDirectory; $acceso.IconLocation = "$destino,0"; $acceso.Save()
    $cambiados++
}
if (Test-Path -LiteralPath $flutter) {
    $acceso = $shell.CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Todo Flutter (respaldo).lnk")
    $acceso.TargetPath = $flutter; $acceso.WorkingDirectory = (Split-Path $flutter); $acceso.IconLocation = "$flutter,0"; $acceso.Save()
}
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
    Start-Process -FilePath $destinoAgente -WindowStyle Hidden
}
# Que el explorador vuelva a leer los iconos de los accesos.
Start-Process -FilePath "$env:SystemRoot\System32\ie4uinit.exe" -ArgumentList '-show' -WindowStyle Hidden -Wait -ErrorAction SilentlyContinue
$version = (Get-Item -LiteralPath $destino).VersionInfo.ProductVersion
Write-Output "Todo $version instalado en $destino; accesos actualizados: $cambiados."
if ($Abrir) { Start-Process -FilePath (Join-Path $InstallDirectory 'todo-rust.exe') }
