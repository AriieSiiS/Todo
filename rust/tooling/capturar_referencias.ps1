# Recorre las secciones de la barra lateral de la app Flutter y guarda una captura de cada una.
param([string]$Carpeta = "$PSScriptRoot\..\..\docs\referencia-ui\flutter", [string]$Sufijo = "oscuro-1080p")
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Raton {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(int f, int x, int y, int d, int e);
  public static void Clic(int x, int y) { SetCursorPos(x, y); mouse_event(2,0,0,0,0); mouse_event(4,0,0,0,0); }
}
"@
$secciones = [ordered]@{ hoy=189; notas=247; proyectos=305; categorias=363; calendario=421; biblioteca=479; hogar=537; miniaturas=595; ropa=653; ajustes=711 }
foreach ($s in $secciones.Keys) {
  & "$PSScriptRoot\captura.ps1" -Salida "$Carpeta\_tmp.png" | Out-Null
  [Raton]::Clic(110, $secciones[$s])
  Start-Sleep -Milliseconds 1500
  & "$PSScriptRoot\captura.ps1" -Salida "$Carpeta\$s-$Sufijo.png"
}
Remove-Item "$Carpeta\_tmp.png" -ErrorAction SilentlyContinue
