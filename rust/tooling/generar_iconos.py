"""Genera crates/todo-ui-kit/src/iconos.rs con los códigos de los iconos de
Material que usa la app Flutter (fuente MaterialIcons-Regular.otf).

Uso: python rust/tooling/generar_iconos.py  (desde la raíz del repo)
"""
import glob
import io
import re
import sys

ICONOS_DART = r"C:\src\flutter\packages\flutter\lib\src\material\icons.dart"
SALIDA = r"rust\crates\todo-ui-kit\src\iconos.rs"

codigos = dict(re.findall(r"static const IconData (\w+) =\s*IconData\(\s*(0x[0-9a-f]+)",
                          open(ICONOS_DART, encoding="utf-8").read()))
usados = set()
for ruta in glob.glob("lib/**/*.dart", recursive=True):
    usados |= set(re.findall(r"Icons\.(\w+)", open(ruta, encoding="utf-8").read()))

lineas = ["//! Iconos de Material (fuente MaterialIcons de Flutter).",
          "//! Generado por rust/tooling/generar_iconos.py: no editar a mano.", ""]
faltan = []
for nombre in sorted(usados):
    if nombre in codigos:
        lineas.append("pub const %s: char = '\\u{%s}';" % (nombre.upper(), codigos[nombre][2:]))
    else:
        faltan.append(nombre)
io.open(SALIDA, "w", encoding="utf-8", newline="\n").write("\n".join(lineas) + "\n")
print(len(usados), "usados;", len(faltan), "sin código:", faltan, file=sys.stderr)
