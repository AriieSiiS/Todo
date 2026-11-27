# Captura la ventana de un proceso (por defecto todo) a PNG a tamaño real.
param([Parameter(Mandatory)][string]$Salida, [string]$Proceso = "todo")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Ventana {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[Ventana]::SetProcessDPIAware() | Out-Null
$p = Get-Process $Proceso -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
$h = $p.MainWindowHandle
[Ventana]::ShowWindow($h, 3) | Out-Null
[Ventana]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 700
$r = New-Object Ventana+RECT
[Ventana]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
$w = $r.Right - $r.Left; $alto = $r.Bottom - $r.Top
$bmp = New-Object System.Drawing.Bitmap $w, $alto
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($r.Left, $r.Top, 0, 0, $bmp.Size)
New-Item -ItemType Directory -Force (Split-Path $Salida) | Out-Null
$bmp.Save($Salida, [System.Drawing.Imaging.ImageFormat]::Png)
"$Salida ${w}x${alto}"
