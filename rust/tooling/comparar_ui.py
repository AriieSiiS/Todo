"""Compara la captura de Flutter con la de Rust.

Uso: python comparar_ui.py referencia.png actual.png salida.png [x y ancho alto] [zoom]

Genera una imagen con tres columnas (Flutter, Rust y diferencias en rojo) del
recorte indicado, y escribe el porcentaje de píxeles que difieren.
"""
import sys

from PIL import Image, ImageChops

ref = Image.open(sys.argv[1]).convert("RGB")
act = Image.open(sys.argv[2]).convert("RGB")
salida = sys.argv[3]
if len(sys.argv) >= 8:
    x, y, w, h = map(int, sys.argv[4:8])
else:
    x, y, w, h = 0, 0, ref.width, ref.height
zoom = float(sys.argv[8]) if len(sys.argv) >= 9 else 1.0
caja = (x, y, x + w, y + h)
a, b = ref.crop(caja), act.crop(caja)
dif = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 24 else 0)
distintos = sum(1 for v in dif.getdata() if v)
rojo = Image.new("RGB", a.size, (255, 0, 0))
marcada = Image.composite(rojo, b, dif)
lienzo = Image.new("RGB", (w * 3 + 20, h), (255, 255, 255))
for i, im in enumerate((a, b, marcada)):
    lienzo.paste(im, (i * (w + 10), 0))
if zoom != 1.0:
    lienzo = lienzo.resize((int(lienzo.width * zoom), int(lienzo.height * zoom)), Image.NEAREST)
lienzo.save(salida)
print(f"{distintos / (w * h) * 100:.2f} % de píxeles distintos")
