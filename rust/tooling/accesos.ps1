# Accesos de Todo: hace que los de la barra de tareas, el menú Inicio y el
# escritorio abran todo-rust.exe con la misma identidad (AppUserModelID) que
# pone la app al arrancar, para que su ventana se agrupe en el icono anclado.
# Los accesos originales de Flutter se guardan la primera vez en
# %LOCALAPPDATA%\Todo\accesos_flutter y queda «Todo Flutter (respaldo)».
# instalar.ps1 lo lanza con una tarea programada: escrito desde algunas
# consolas (apps empaquetadas), %APPDATA% queda virtualizado y el explorador
# no ve los cambios.
param([string]$InstallDirectory = "$env:LOCALAPPDATA\Programs\Todo-rust")

$ErrorActionPreference = 'Stop'
# La misma que IDENTIDAD en crates/todo-avisos/src/sistema.rs.
$identidad = 'AlejandroAfonso.Todo.Rust'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;

public static class IdentidadAcceso {
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPropertyStore {
        void GetCount(out uint total);
        void GetAt(uint indice, out Clave clave);
        void GetValue(ref Clave clave, out Valor valor);
        void SetValue(ref Clave clave, ref Valor valor);
        void Commit();
    }
    [StructLayout(LayoutKind.Sequential, Pack = 4)]
    struct Clave { public Guid Formato; public uint Id; }
    [StructLayout(LayoutKind.Explicit)]
    struct Valor { [FieldOffset(0)] public ushort Tipo; [FieldOffset(8)] public IntPtr Texto; }

    public static void Poner(string acceso, string identidad) {
        var tipo = Type.GetTypeFromCLSID(new Guid("00021401-0000-0000-C000-000000000046"));
        object enlace = Activator.CreateInstance(tipo);
        try {
            ((IPersistFile)enlace).Load(acceso, 2);
            var clave = new Clave { Formato = new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3"), Id = 5 };
            var valor = new Valor { Tipo = 31, Texto = Marshal.StringToCoTaskMemUni(identidad) };
            try {
                var propiedades = (IPropertyStore)enlace;
                propiedades.SetValue(ref clave, ref valor);
                propiedades.Commit();
            } finally { Marshal.FreeCoTaskMem(valor.Texto); }
            ((IPersistFile)enlace).Save(acceso, true);
        } finally { Marshal.ReleaseComObject(enlace); }
    }
}
'@

$destino = Join-Path $InstallDirectory 'todo-rust.exe'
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
# Siempre hay un acceso en el menú Inicio (búsqueda de Windows).
$inicio = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Todo.lnk"
if (-not (Test-Path -LiteralPath $inicio)) { $accesos = @($accesos) + (New-Object IO.FileInfo $inicio) }
$cambiados = 0
foreach ($archivo in $accesos) {
    if (-not (Test-Path -LiteralPath $respaldo)) { New-Item -ItemType Directory -Path $respaldo -Force | Out-Null }
    $copia = Join-Path $respaldo (($archivo.FullName -replace '[:\\]', '_'))
    if ((Test-Path -LiteralPath $archivo.FullName) -and -not (Test-Path -LiteralPath $copia)) { Copy-Item -LiteralPath $archivo.FullName -Destination $copia }
    $acceso = $shell.CreateShortcut($archivo.FullName)
    $acceso.TargetPath = $destino
    $acceso.WorkingDirectory = $InstallDirectory
    $acceso.IconLocation = "$destino,0"
    $acceso.Arguments = ''
    $acceso.Description = 'Todo'
    $acceso.Save()
    [IdentidadAcceso]::Poner($archivo.FullName, $identidad)
    $cambiados++
}
if (Test-Path -LiteralPath $flutter) {
    $acceso = $shell.CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Todo Flutter (respaldo).lnk")
    $acceso.TargetPath = $flutter; $acceso.WorkingDirectory = (Split-Path $flutter); $acceso.IconLocation = "$flutter,0"; $acceso.Save()
}
# Que el explorador vuelva a leer los iconos de los accesos.
Start-Process -FilePath "$env:SystemRoot\System32\ie4uinit.exe" -ArgumentList '-show' -WindowStyle Hidden -Wait -ErrorAction SilentlyContinue
Write-Output "Accesos actualizados: $cambiados."
