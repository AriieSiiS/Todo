# Diccionarios de lore en KOReader

El agente local de Todo convierte las fichas Markdown de Obsidian en un
diccionario StarDict por libro. El Kindle recibe los diccionarios mediante su
conexión HTTPS emparejada habitual y guarda los archivos en `data/dict`.
En el lector, mantén pulsado un nombre para mostrar su definición. Para un
nombre compuesto, selecciona el texto y pulsa «Diccionario». Una vez recibido,
el diccionario funciona con el Wi-Fi apagado.

La fuente es el contenido actual de las fichas seleccionadas en Obsidian.
El capítulo y el progreso de lectura son independientes del diccionario.
Cada ficha muestra las propiedades principales, el primer párrafo y el resto
del texto de la nota en su orden original. Se conservan las secciones, listas,
tablas y citas. Los demás campos y las relaciones aparecen a continuación.
Los nombres, los alias y los apellidos de personajes se pueden buscar.
KOReader da prioridad al diccionario del libro abierto.
La ficha muestra el nombre una vez y aprovecha la altura de la pantalla para
la definición. En «Relaciones», toca un nombre subrayado para abrir su ficha.
Las flechas recorren las fichas que has visitado. Si vuelves atrás y abres otra
relación, el historial continúa por esa ficha. Tanto «Salir» como la X de la
cabecera cierran la consulta entera y devuelven al libro.
Los enlaces funcionan sin conexión y se generan a partir
de las referencias de Obsidian que tienen ficha en el diccionario del libro.
Las imágenes y las galerías de retratos se omiten de la definición. Los
enlaces de navegación al inicio de la nota se muestran al final.
La ficha del libro da el título del diccionario.

## Libros y carpetas

Crear `kindle_lore.json` en `%LOCALAPPDATA%\Todo\lan_sync`. El archivo se lee
al sincronizar. Cada entrada de `libros` tiene un `id` estable y distinto,
una `nota` y una lista `fichas` con carpetas relativas a `vault`. Se incluyen
las notas Markdown con propiedad `tipo` de esas carpetas y sus subcarpetas.
Configura un ámbito propio cuando varios libros compartan el mismo universo.
Para Horus se usan las fichas de conceptos, lugares, organizaciones y personajes.

```json
{
  "vault": "C:/ruta/al/vault",
  "libros": [
    {
      "id": "horus",
      "nota": "Libros/Warhammer 40.000/Saga Herejía de Horus/Horus - Señor de la guerra/Horus, señor de la guerra.md",
      "fichas": ["Warhammer 40K/Conceptos", "Warhammer 40K/Lugares", "Warhammer 40K/Organizaciones", "Warhammer 40K/Personajes"]
    }
  ]
}
```

Todo comprueba las fichas al sincronizar y envía el contenido cuando cambia.
KOReader conserva los diccionarios descargados si se interrumpe la conexión.
Para forzar una consulta al PC, usa «Sincronizar con Todo» en el menú de KOReader.

El agente sirve únicamente las definiciones generadas en `GET /v1/kindle/lore`,
con la credencial Kindle. La ruta admite la revisión de la copia local para
evitar reenviar diccionarios idénticos. Añadir un libro solo requiere otra
entrada en la configuración.
