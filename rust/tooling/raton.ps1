# Pulsa, mueve, suelta o hace clic con el ratón para probar la app.
# Ejemplo: .\raton.ps1 -Accion abajo -X 302 -Y 244 ; .\raton.ps1 -Accion mover -X 302 -Y 320 ; .\raton.ps1 -Accion arriba
param([ValidateSet("abajo", "mover", "arriba", "clic")][string]$Accion, [int]$X, [int]$Y, [int]$Pasos = 8)
Add-Type -Namespace W -Name Raton -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, System.UIntPtr e);
public struct POINT { public int X; public int Y; }
'@ -ErrorAction SilentlyContinue
switch ($Accion) {
    "abajo" { [W.Raton]::SetCursorPos($X, $Y) | Out-Null; Start-Sleep -Milliseconds 100; [W.Raton]::mouse_event(0x2, 0, 0, 0, [UIntPtr]::Zero) }
    "mover" {
        $p = New-Object W.Raton+POINT; [W.Raton]::GetCursorPos([ref]$p) | Out-Null
        for ($i = 1; $i -le $Pasos; $i++) {
            [W.Raton]::SetCursorPos([int]($p.X + ($X - $p.X) * $i / $Pasos), [int]($p.Y + ($Y - $p.Y) * $i / $Pasos)) | Out-Null
            Start-Sleep -Milliseconds 30
        }
    }
    "arriba" { [W.Raton]::mouse_event(0x4, 0, 0, 0, [UIntPtr]::Zero) }
    "clic" {
        [W.Raton]::SetCursorPos($X, $Y) | Out-Null; Start-Sleep -Milliseconds 150
        [W.Raton]::mouse_event(0x2, 0, 0, 0, [UIntPtr]::Zero); [W.Raton]::mouse_event(0x4, 0, 0, 0, [UIntPtr]::Zero)
    }
}
