# Compila el espacio de trabajo y deja el registro en target\compilar.log
param([string]$Orden = "build -p todo-app")
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force target | Out-Null
cmd /c "cargo $Orden > target\compilar.log 2>&1"
"FIN $LASTEXITCODE" | Out-File -Append -Encoding utf8 target\compilar.log
