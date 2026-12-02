# Gemelo 3D (visor nuevo)

Visor del piso hecho desde cero en Three.js. Sustituye al de `web/home_twin`,
que se conserva sin cambios (su página y su compilado antiguos están guardados
allí como `index.legacy.html` y `scene.legacy.js`).

- `src/casa.js`: datos del piso. Estancias, muros, puertas, ventanas, colores.
- `src/construir.js`: convierte esos datos en geometría. Cada estancia es una
  pieza independiente con dos formas: encajada en la casa o sola (diorama).
- `src/texturas.js`: texturas de suelo generadas por código.
- `src/main.js`: cámara, luz, ambientes, botones y cambio de vista.

Las integraciones de la app (luces, persianas, clima, selección) están
apartadas: `main.js` deja definidas las funciones que Todo llama, sin efecto.

Compilar: `npm install` y `npm run build` en esta carpeta. Genera
`assets/home_twin_web/scene.js` e `index.html`. Para verlo en la app instalada
basta copiar esos dos archivos a
`%LOCALAPPDATA%\Programs\Todo\data\flutter_assets\assets\home_twin_web`
y pulsar «Actualizar maqueta».
