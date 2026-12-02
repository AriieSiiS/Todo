import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import datosMando from './mando.bin';
import simbolosMando from './mando_simbolos.webp';
import botonesMando from './mando_botones.webp';

// Catálogo de muebles. Cada modelo se construye con el origen en el centro de su
// huella, sobre el suelo, y con el frente mirando a +Z. Medidas en metros.
// `superficies` son las baldas donde más adelante se podrán apoyar objetos.

const cubo = new THREE.BoxGeometry(1, 1, 1);
const materiales = new Map();
// Veta de madera: una textura de vetas largas (y su copia girada para las piezas altas).
const vetas = [];
export function texturaVeta(vertical) {
  if (!vetas.length) {
    const lienzo = document.createElement('canvas');
    lienzo.width = lienzo.height = 256;
    const c = lienzo.getContext('2d');
    c.fillStyle = '#ececec';
    c.fillRect(0, 0, 256, 256);
    let semilla = 41;
    const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
    for (let i = 0; i < 90; i++) {
      const y = azar() * 256;
      const tono = 150 + Math.floor(azar() * 100);
      c.strokeStyle = `rgba(${tono},${tono},${tono},${0.25 + azar() * 0.4})`;
      c.lineWidth = 0.6 + azar() * 2.2;
      c.beginPath();
      c.moveTo(-4, y);
      c.bezierCurveTo(80, y + azar() * 10 - 5, 170, y + azar() * 10 - 5, 260, y + azar() * 6 - 3);
      c.stroke();
    }
    for (const giro of [0, Math.PI / 2]) {
      const textura = new THREE.CanvasTexture(lienzo);
      textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
      textura.colorSpace = THREE.SRGBColorSpace;
      textura.rotation = giro;
      vetas.push(textura);
    }
  }
  return vetas[vertical ? 1 : 0];
}
// Colores que parecen madera por el tono pero no lo son (azulejo, mármol, pienso, lavabos, tubos).
const NO_MADERA = new Set(['#cdbb9c', '#c2ae8c', '#cfc2b0', '#9a6233', '#b5763c', '#d9903f', '#b87428', '#d9603a', '#d9a25a', '#d8cfb8']);
const maderas = new Map();
function esMadera(color, extra) {
  if (typeof color !== 'string' || NO_MADERA.has(color)) return false;
  if (extra.metalness || extra.transparent || extra.emissive || extra.side) return false;
  if (!maderas.has(color)) {
    const tono = new THREE.Color(color).getHSL({});
    maderas.set(color, tono.h * 360 >= 8 && tono.h * 360 <= 48 && tono.s > 0.22 && tono.l > 0.12 && tono.l < 0.82);
  }
  return maderas.get(color);
}
// Todo lo que tiene color de madera lleva veta; `vertical` la gira para las piezas más altas que anchas.
function material(color, extra = {}, vertical = false) {
  const madera = esMadera(color, extra);
  const clave = color + JSON.stringify(extra) + (madera && vertical ? 'v' : '');
  if (!materiales.has(clave)) {
    const veta = madera ? texturaVeta(vertical) : null;
    materiales.set(clave, new THREE.MeshStandardMaterial({ color, roughness: 0.8, ...extra,
      ...(madera ? { map: veta, bumpMap: veta, bumpScale: 0.3 } : {}) }));
  }
  return materiales.get(clave);
}

function pieza(grupo, color, ancho, alto, fondo, x, y, z, extra) {
  const malla = new THREE.Mesh(cubo, material(color, extra, alto > Math.max(ancho, fondo)));
  malla.scale.set(ancho, alto, fondo);
  malla.position.set(x, y + alto / 2, z);
  malla.castShadow = !extra?.transparent;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}

function blando(grupo, color, ancho, alto, fondo, x, y, z, radio = 0.06) {
  const malla = new THREE.Mesh(new RoundedBoxGeometry(ancho, alto, fondo, 3, radio),
    material(color, { roughness: 0.95 }));
  malla.position.set(x, y + alto / 2, z);
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}

// Parte móvil: al pulsarla pasa de `cerrado` a `abierto` y vuelve.
function movil(nodo, propiedad, cerrado, abierto) {
  nodo.userData.animacion = { propiedad, cerrado, abierto, estado: 0, objetivo: 0 };
  return nodo;
}

// Carcasa hueca con baldas: laterales, techo, base, trasera y estantes.
function carcasa(grupo, color, ancho, alto, fondo, baldas, x = 0, grosor = 0.02) {
  const superficies = [];
  pieza(grupo, color, grosor, alto, fondo, x - ancho / 2 + grosor / 2, 0, 0);
  pieza(grupo, color, grosor, alto, fondo, x + ancho / 2 - grosor / 2, 0, 0);
  pieza(grupo, color, ancho - grosor * 2, grosor, fondo, x, alto - grosor, 0);
  pieza(grupo, color, ancho - grosor * 2, 0.06, fondo, x, 0, 0);
  pieza(grupo, color, ancho - grosor * 2, alto, 0.008, x, 0, -fondo / 2 + 0.004);
  superficies.push({ x, y: 0.06, ancho: ancho - grosor * 2, fondo });
  for (const altura of baldas) {
    pieza(grupo, color, ancho - grosor * 2, grosor, fondo - 0.02, x, altura, -0.01);
    superficies.push({ x, y: altura + grosor, ancho: ancho - grosor * 2, fondo: fondo - 0.02 });
  }
  return superficies;
}

function puertaDeCristal(color, ancho, alto, bisagraIzquierda) {
  const eje = new THREE.Group();
  const hoja = new THREE.Group();
  const marco = 0.045;
  pieza(hoja, color, marco, alto, 0.02, marco / 2, 0, 0);
  pieza(hoja, color, marco, alto, 0.02, ancho - marco / 2, 0, 0);
  pieza(hoja, color, ancho - marco * 2, marco, 0.02, ancho / 2, 0, 0);
  pieza(hoja, color, ancho - marco * 2, marco, 0.02, ancho / 2, alto - marco, 0);
  pieza(hoja, '#cfe2e6', ancho - marco * 2, alto - marco * 2, 0.006, ancho / 2, marco, 0,
    { transparent: true, opacity: 0.25, roughness: 0.1 });
  if (!bisagraIzquierda) hoja.rotation.y = Math.PI;
  eje.add(hoja);
  return movil(eje, 'rotation.y', 0, bisagraIzquierda ? -1.9 : 1.9);
}

// Puerta lisa con tirador. La bisagra queda en el origen del grupo.
function puertaLisa(color, ancho, alto, bisagraIzquierda, grosor = 0.018, relieve = null) {
  const eje = new THREE.Group();
  const hoja = new THREE.Group();
  pieza(hoja, color, ancho, alto, grosor, ancho / 2, 0, 0);
  pieza(hoja, '#3a3632', 0.015, 0.1, 0.02, ancho - 0.04, alto / 2 - 0.05, grosor / 2 + 0.01, { metalness: 0.5, roughness: 0.4 });
  if (relieve) pieza(hoja, relieve, ancho - 0.2, alto - 0.24, 0.012, ancho / 2, 0.12, grosor / 2 + 0.004);
  if (!bisagraIzquierda) {
    hoja.rotation.y = Math.PI;
    for (const parte of hoja.children.slice(1)) parte.position.z *= -1;
  }
  eje.add(hoja);
  return movil(eje, 'rotation.y', 0, bisagraIzquierda ? -1.5 : 1.5);
}

// Prisma triangular de lado 1 y alto 1, con el ángulo recto en la esquina trasera izquierda.
const triangulo = new THREE.Shape([new THREE.Vector2(-0.5, 0.5), new THREE.Vector2(-0.5, -0.5), new THREE.Vector2(0.5, 0.5)]);
const prisma = new THREE.ExtrudeGeometry(triangulo, { depth: 1, bevelEnabled: false });
prisma.rotateX(-Math.PI / 2);
function cuna(grupo, color, lado, alto, y) {
  const malla = new THREE.Mesh(prisma, material(color));
  malla.scale.set(lado, alto, lado);
  malla.position.y = y;
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}

// Altillo de pino con dos puertas, como el del armario del baño.
function altillo(grupo, ancho, alto, fondo, x, y, z) {
  const pino = '#a8572b';
  const caja = new THREE.Group();
  const superficies = carcasa(caja, pino, ancho, alto, fondo, []);
  for (const izquierda of [true, false]) {
    const puerta = puertaLisa(pino, ancho / 2 - 0.01, alto - 0.04, izquierda, 0.022, '#b9652f');
    puerta.position.set(izquierda ? -ancho / 2 + 0.005 : ancho / 2 - 0.005, 0.02, fondo / 2 + 0.012);
    caja.add(puerta);
  }
  caja.position.set(x, y, z);
  grupo.add(caja);
  return superficies.map((s) => ({ ...s, x: s.x + x, y: s.y + y }));
}

// Módulo bajo de cocina: zócalo y encimera de granito con el cuerpo del color dado.
const GRANITO = '#6b635b';
const MENTA = '#cfe3d2';
function moduloBajo(grupo, ancho, color) {
  pieza(grupo, GRANITO, ancho, 0.1, 0.5, 0, 0, -0.03);
  pieza(grupo, color, ancho, 0.76, 0.56, 0, 0.1, -0.02);
  pieza(grupo, GRANITO, ancho, 0.04, 0.62, 0, 0.86, 0, { roughness: 0.4 });
  return [{ x: 0, y: 0.9, ancho, fondo: 0.62 }];
}
function tirador(grupo, x, y, z, ancho = 0.14) {
  pieza(grupo, '#b9b4a8', ancho, 0.015, 0.02, x, y, z, { metalness: 0.6, roughness: 0.35 });
}
function cajonFrente(grupo, color, ancho, alto, x, y, z) {
  const cajon = new THREE.Group();
  pieza(cajon, color, ancho, alto, 0.018, 0, 0, 0);
  tirador(cajon, 0, alto - 0.06, 0.018);
  pieza(cajon, '#e9e7e0', ancho - 0.06, 0.012, 0.42, 0, 0.02, -0.21);
  cajon.position.set(x, y, z);
  grupo.add(movil(cajon, 'position.z', z, z + 0.3));
}

const tubo = new THREE.CylinderGeometry(1, 1, 1, 24);
function cilindro(grupo, color, radioX, alto, radioZ, x, y, z, extra) {
  const malla = new THREE.Mesh(tubo, material(color, extra));
  malla.scale.set(radioX, alto, radioZ);
  malla.position.set(x, y + alto / 2, z);
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}

// Vitrina blanca del conjunto de la tele: puerta mitad cristal, mitad panel gris.
function vitrinaBlanca(grupo, alto, baldas, puertaDesde, puertaHasta) {
  const blanco = '#f1f0ec';
  const superficies = carcasa(grupo, blanco, 0.5, alto, 0.35, baldas);
  superficies.push({ x: 0, y: alto, ancho: 0.5, fondo: 0.35 });
  pieza(grupo, blanco, 0.49, puertaDesde - 0.03, 0.018, 0, 0.02, 0.184);
  pieza(grupo, blanco, 0.49, alto - puertaHasta - 0.01, 0.018, 0, puertaHasta + 0.01, 0.184);
  const puerta = puertaDeCristal(blanco, 0.49, puertaHasta - puertaDesde, true);
  const panel = new THREE.Mesh(cubo, material('#b9b7b2'));
  panel.scale.set(0.2, puertaHasta - puertaDesde - 0.09, 0.012);
  panel.position.set(0.345, (puertaHasta - puertaDesde) / 2, 0.004);
  puerta.children[0].add(panel);
  puerta.position.set(-0.245, puertaDesde, 0.186);
  grupo.add(puerta);
  return superficies;
}

// Roble claro de los muebles del recibidor, con frentes enmarcados y rejilla de mimbre.
const ROBLE = '#cfa97c';
let mimbre = null;
function texturaMimbre() {
  if (mimbre) return mimbre;
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = 64;
  const c = lienzo.getContext('2d');
  c.fillStyle = '#d9b56c';
  c.fillRect(0, 0, 64, 64);
  for (let i = 0; i < 8; i++) for (let j = 0; j < 8; j++) {
    c.fillStyle = (i + j) % 2 ? '#c59a4f' : '#e6c98a';
    c.fillRect(i * 8 + 1, j * 8 + 1, 6, 6);
  }
  mimbre = new THREE.CanvasTexture(lienzo);
  mimbre.wrapS = mimbre.wrapT = THREE.RepeatWrapping;
  mimbre.colorSpace = THREE.SRGBColorSpace;
  return mimbre;
}
// Frente con marco fino; el panel va liso o de rejilla. Origen abajo, en el centro.
function frenteEnmarcado(grupo, ancho, alto, rejilla) {
  pieza(grupo, ROBLE, ancho, alto, 0.018, 0, 0, 0);
  const m = 0.022;
  pieza(grupo, '#c29c70', ancho, m, 0.006, 0, 0, 0.012);
  pieza(grupo, '#c29c70', ancho, m, 0.006, 0, alto - m, 0.012);
  for (const x of [-ancho / 2 + m / 2, ancho / 2 - m / 2]) pieza(grupo, '#c29c70', m, alto, 0.006, x, 0, 0.012);
  if (rejilla) {
    const textura = texturaMimbre().clone();
    textura.repeat.set((ancho - m * 2) / 0.05, (alto - m * 2) / 0.05);
    textura.needsUpdate = true;
    const panel = new THREE.Mesh(cubo, new THREE.MeshStandardMaterial({ map: textura, roughness: 0.9 }));
    panel.scale.set(ancho - m * 2, alto - m * 2, 0.004);
    panel.position.set(0, alto / 2, 0.011);
    grupo.add(panel);
  }
}
// Base con patas en las esquinas y un travesaño delante y detrás.
function patasRoble(grupo, ancho, fondo, alto) {
  for (const x of [-ancho / 2 + 0.02, ancho / 2 - 0.02]) {
    for (const z of [-fondo / 2 + 0.02, fondo / 2 - 0.02]) pieza(grupo, ROBLE, 0.04, alto, 0.04, x, 0, z);
  }
  for (const z of [-fondo / 2 + 0.02, fondo / 2 - 0.02]) pieza(grupo, ROBLE, ancho, 0.03, 0.03, 0, alto - 0.03, z);
}

// Ajedrez: tablero de cielo con nubes y piezas torneadas.
// Ruido suave por octavas para pintar nubes con forma de cúmulo.
function ruido(x, y) {
  const trozo = (i, j) => {
    const n = Math.sin(i * 127.1 + j * 311.7) * 43758.5453;
    return n - Math.floor(n);
  };
  let total = 0;
  let peso = 0.5;
  for (let octava = 0; octava < 5; octava++) {
    const i = Math.floor(x);
    const j = Math.floor(y);
    const fx = x - i;
    const fy = y - j;
    const sx = fx * fx * (3 - 2 * fx);
    const sy = fy * fy * (3 - 2 * fy);
    const arriba = trozo(i, j) + (trozo(i + 1, j) - trozo(i, j)) * sx;
    const abajo = trozo(i, j + 1) + (trozo(i + 1, j + 1) - trozo(i, j + 1)) * sx;
    total += (arriba + (abajo - arriba) * sy) * peso;
    peso /= 2;
    x = x * 2 + 17.3;
    y = y * 2 + 9.1;
  }
  return total;
}
function lienzoCielo(lado, cuadros) {
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = lado;
  const c = lienzo.getContext('2d');
  const imagen = c.createImageData(lado, lado);
  const escala = 5.2 / lado;
  const paso = lado / 8;
  for (let y = 0; y < lado; y++) {
    for (let x = 0; x < lado; x++) {
      const p = (y * lado + x) * 4;
      if (cuadros && (Math.floor(x / paso) + Math.floor(y / paso)) % 2 === 0) {
        imagen.data.set([246, 248, 251, 255], p);
        continue;
      }
      // Cielo azul que aclara hacia abajo; la nube tiene borde definido, panza gris azulada y cresta blanca.
      const altura = y / lado;
      const cielo = [44 + altura * 50, 120 + altura * 52, 208 + altura * 28];
      const densidad = ruido(x * escala, y * escala * 1.7);
      const nube = Math.min(1, Math.max(0, (densidad - 0.5) / 0.07));
      const luz = Math.min(1, Math.max(0, (densidad - ruido(x * escala + 0.05, y * escala * 1.7 + 0.14)) * 9 + 0.72));
      const blanco = [205 + 50 * luz, 216 + 39 * luz, 232 + 23 * luz];
      const mezcla = nube * nube * (3 - 2 * nube);
      for (let k = 0; k < 3; k++) imagen.data[p + k] = cielo[k] + (blanco[k] - cielo[k]) * mezcla;
      imagen.data[p + 3] = 255;
    }
  }
  c.putImageData(imagen, 0, 0);
  const textura = new THREE.CanvasTexture(lienzo);
  textura.colorSpace = THREE.SRGBColorSpace;
  textura.anisotropy = 8;
  return textura;
}
let cieloTablero = null;
let cieloCaja = null;

// Perfil torneado de cada pieza: pares [radio, altura] en milímetros.
const BASE_PIEZA = [[0, 0], [13, 0], [14, 1.5], [14, 4], [12.5, 5.5], [10, 6.5]];
const PERFILES = {
  peon: [...BASE_PIEZA, [6, 9], [4, 15], [3.4, 20], [6.2, 21], [6.2, 22.5], [3.6, 23.5],
    [5.6, 25.5], [6.8, 28.5], [6.2, 31.5], [4, 33.6], [0, 34.4]],
  alfil: [...BASE_PIEZA, [6.5, 9.5], [4.2, 20], [3.4, 31], [6.6, 32], [6.6, 33.8], [3.6, 34.8],
    [5.4, 37.5], [5.9, 41], [4.6, 45], [2.4, 48], [2.9, 49.5], [2.2, 51.5], [0, 52.2]],
  dama: [...BASE_PIEZA, [7, 9.5], [4.6, 22], [3.8, 36], [7.4, 37.2], [7.4, 39], [4.2, 40],
    [5, 43], [7.6, 48], [8.2, 49.5], [6, 50], [4.4, 49.2], [3.2, 51], [4.2, 53.5], [3.4, 56], [0, 57.2]],
  rey: [...BASE_PIEZA, [7.4, 9.5], [5, 24], [4.2, 40], [8, 41.2], [8, 43.2], [4.6, 44.2],
    [5.4, 47], [8.2, 52.5], [8.6, 54.5], [6.4, 56], [2.2, 57]],
  torre: [...BASE_PIEZA, [8, 9], [7, 14], [6.6, 27], [9.4, 28.5], [9.6, 30], [9.6, 37],
    [7, 37], [7, 32.5], [0, 32.5]],
  caballo: [...BASE_PIEZA, [8, 9], [7, 11.5], [0, 12]],
};
const tornos = new Map();
function torno(tipo) {
  if (!tornos.has(tipo)) {
    // El perfil se suaviza con una curva para que la pieza salga torneada y no a facetas.
    const puntos = PERFILES[tipo].map(([radio, altura]) => new THREE.Vector2(radio / 1000, altura / 1000));
    const curva = new THREE.SplineCurve(puntos).getPoints(puntos.length * 6)
      .map((punto) => new THREE.Vector2(Math.max(punto.x, 0), punto.y));
    tornos.set(tipo, new THREE.LatheGeometry(tipo === 'torre' ? puntos : curva, 48));
  }
  return tornos.get(tipo);
}
// Cabeza del caballo: perfil con hocico, oreja y crin, mirando hacia delante (+Z).
let cabezaCaballo = null;
function cabeza() {
  if (cabezaCaballo) return cabezaCaballo;
  const f = new THREE.Shape();
  const m = (x, y) => [x / 1000, y / 1000];
  f.moveTo(...m(-8, 0));
  f.lineTo(...m(8, 0));
  f.bezierCurveTo(...m(10, 6), ...m(8.5, 12), ...m(5.5, 16.5));
  f.bezierCurveTo(...m(9, 15.5), ...m(13, 14.5), ...m(15, 16.5));
  f.bezierCurveTo(...m(17, 18.5), ...m(16.5, 22.5), ...m(14.5, 24.5));
  f.bezierCurveTo(...m(12, 28), ...m(9.5, 31), ...m(6.5, 33));
  f.lineTo(...m(5.5, 38.5));
  f.lineTo(...m(1.5, 34.5));
  f.bezierCurveTo(...m(-5, 34), ...m(-10.5, 28), ...m(-11.5, 20));
  f.bezierCurveTo(...m(-12, 12), ...m(-10, 5), ...m(-8, 0));
  cabezaCaballo = new THREE.ExtrudeGeometry(f, { depth: 0.006, bevelEnabled: true, bevelThickness: 0.0028, bevelSize: 0.0024, bevelSegments: 5, curveSegments: 16 });
  cabezaCaballo.translate(0, 0, -0.003);
  cabezaCaballo.rotateY(-Math.PI / 2);
  return cabezaCaballo;
}
// Almena de la torre: un tramo de corona.
let almenaTorre = null;
function almena() {
  if (almenaTorre) return almenaTorre;
  const f = new THREE.Shape();
  f.absarc(0, 0, 0.0096, -0.33, 0.33, false);
  f.absarc(0, 0, 0.0068, 0.33, -0.33, true);
  almenaTorre = new THREE.ExtrudeGeometry(f, { depth: 0.0042, bevelEnabled: false, curveSegments: 8 });
  almenaTorre.rotateX(-Math.PI / 2);
  return almenaTorre;
}
const esfera = new THREE.SphereGeometry(1, 20, 14);
const lacas = new Map();
function laca(color) {
  if (!lacas.has(color)) {
    lacas.set(color, new THREE.MeshPhysicalMaterial({ color, roughness: 0.32, clearcoat: 0.7, clearcoatRoughness: 0.25 }));
  }
  return lacas.get(color);
}
function figura(grupo, color, tipo, x, y, z, haciaDelante) {
  const mate = laca(color);
  const malla = (geometria) => {
    const m = new THREE.Mesh(geometria, mate);
    m.castShadow = true;
    m.receiveShadow = true;
    return m;
  };
  const pieza3d = new THREE.Group();
  pieza3d.add(malla(torno(tipo)));
  // Fieltro bajo la base.
  const fieltro = new THREE.Mesh(tubo, material('#2f4a3a', { roughness: 1 }));
  fieltro.scale.set(0.0128, 0.0006, 0.0128);
  fieltro.position.y = 0.0003;
  pieza3d.add(fieltro);
  if (tipo === 'caballo') {
    const c = malla(cabeza());
    c.position.y = 0.0105;
    if (!haciaDelante) c.rotation.y = Math.PI;
    pieza3d.add(c);
    // Ojos y ollares.
    const sentido = haciaDelante ? 1 : -1;
    for (const lado of [-1, 1]) {
      const ojo = new THREE.Mesh(esfera, material('#1d2a3a', { roughness: 0.3 }));
      ojo.scale.setScalar(0.0011);
      ojo.position.set(lado * 0.0056, 0.0105 + 0.0275, sentido * 0.0075);
      pieza3d.add(ojo);
    }
  } else if (tipo === 'torre') {
    for (let i = 0; i < 6; i++) {
      const a = malla(almena());
      a.position.y = 0.037;
      a.rotation.y = i * Math.PI / 3;
      pieza3d.add(a);
    }
  } else if (tipo === 'rey') {
    for (const [ancho, alto, altura] of [[0.0032, 0.012, 0.0568], [0.0095, 0.0032, 0.0612]]) {
      const palo = new THREE.Mesh(new RoundedBoxGeometry(ancho, alto, 0.0032, 2, 0.0008), mate);
      palo.position.y = altura + alto / 2;
      palo.castShadow = true;
      pieza3d.add(palo);
    }
  } else if (tipo === 'dama') {
    // Corona de perlas y remate.
    for (let i = 0; i < 8; i++) {
      const perla = malla(esfera);
      perla.scale.setScalar(0.0016);
      perla.position.set(Math.cos(i * Math.PI / 4) * 0.0076, 0.0502, Math.sin(i * Math.PI / 4) * 0.0076);
      pieza3d.add(perla);
    }
    const remate = malla(esfera);
    remate.scale.setScalar(0.0028);
    remate.position.y = 0.0588;
    pieza3d.add(remate);
  }
  pieza3d.position.set(x, y, z);
  grupo.add(pieza3d);
}

// Tapizado: tela con trama, para que los sofás no parezcan de plástico.
let trama = null;
let flores = null;
const tapizados = new Map();
function lienzoTela(lado) {
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = lado;
  return [lienzo, lienzo.getContext('2d')];
}
function texturaTela(lienzo, repeticion) {
  const textura = new THREE.CanvasTexture(lienzo);
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.repeat.set(repeticion, repeticion);
  textura.colorSpace = THREE.SRGBColorSpace;
  return textura;
}
function tapizado(color) {
  if (!trama) {
    const [lienzo, c] = lienzoTela(128);
    let semilla = 11;
    const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
    for (let i = 0; i < 64; i++) for (let j = 0; j < 64; j++) {
      const tono = 205 + Math.floor(azar() * 50) - ((i + j) % 2 ? 14 : 0);
      c.fillStyle = `rgb(${tono},${tono},${tono})`;
      c.fillRect(i * 2, j * 2, 2, 2);
    }
    trama = texturaTela(lienzo, 0.5);
  }
  if (!tapizados.has(color)) {
    tapizados.set(color, new THREE.MeshStandardMaterial({ color, map: trama, bumpMap: trama, bumpScale: 0.8, roughness: 1 }));
  }
  return tapizados.get(color);
}
// Tela clara de florecitas de los sillones y el sofá clásicos.
function tapizadoFlores() {
  if (flores) return flores;
  tapizado('#ffffff');
  const [lienzo, c] = lienzoTela(256);
  let semilla = 23;
  const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 128; i++) for (let j = 0; j < 128; j++) {
    const t = Math.floor(azar() * 14) - ((i + j) % 2 ? 7 : 0);
    c.fillStyle = `rgb(${232 + t},${222 + t},${204 + t})`;
    c.fillRect(i * 2, j * 2, 2, 2);
  }
  const colores = ['#a3283a', '#b8455a', '#7b4a8c', '#a3283a', '#c2672f'];
  for (let n = 0; n < 34; n++) {
    const x = azar() * 256;
    const y = azar() * 256;
    const giro = azar() * 6.28;
    for (const [dx, dy] of [[0, 0], [256, 0], [-256, 0], [0, 256], [0, -256]]) {
      c.save();
      c.translate(x + dx, y + dy);
      c.rotate(giro);
      c.fillStyle = '#6f8452';
      for (const a of [0.5, 2.6, 4.4]) {
        c.beginPath();
        c.ellipse(Math.cos(a) * 9, Math.sin(a) * 9, 6, 2.6, a, 0, Math.PI * 2);
        c.fill();
      }
      c.fillStyle = colores[n % colores.length];
      for (let k = 0; k < 5; k++) {
        c.beginPath();
        c.arc(Math.cos(k * 1.257) * 4.6, Math.sin(k * 1.257) * 4.6, 3.4, 0, Math.PI * 2);
        c.fill();
      }
      c.fillStyle = '#e9c66a';
      c.beginPath();
      c.arc(0, 0, 2, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }
  }
  flores = new THREE.MeshStandardMaterial({ map: texturaTela(lienzo, 0.3), bumpMap: trama, bumpScale: 0.8, roughness: 1 });
  return flores;
}
// La tela se proyecta por caras para que la trama mida lo mismo en cualquier pieza.
function telaUniforme(geometria) {
  const p = geometria.attributes.position;
  const n = geometria.attributes.normal;
  const uv = geometria.attributes.uv;
  for (let i = 0; i < p.count; i++) {
    const ax = Math.abs(n.getX(i));
    const ay = Math.abs(n.getY(i));
    const az = Math.abs(n.getZ(i));
    if (ax >= ay && ax >= az) uv.setXY(i, p.getZ(i) * 10, p.getY(i) * 10);
    else if (ay >= az) uv.setXY(i, p.getX(i) * 10, p.getZ(i) * 10);
    else uv.setXY(i, p.getX(i) * 10, p.getY(i) * 10);
  }
  return geometria;
}
function mullido(grupo, color, ancho, alto, fondo, x, y, z, radio = 0.07) {
  const tela = color === 'flores' ? tapizadoFlores() : tapizado(color);
  const malla = new THREE.Mesh(telaUniforme(new RoundedBoxGeometry(ancho, alto, fondo, 6, radio)), tela);
  malla.position.set(x, y + alto / 2, z);
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}
// Piezas de los muebles clásicos: madera torneada en curva y tableros recortados con canto redondo.
const NOGAL = new THREE.MeshStandardMaterial({ color: '#6b3620', roughness: 0.42 });
function sombra(malla, grupo) {
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}
function curvo(grupo, puntos, radio, mat = NOGAL) {
  const curva = new THREE.CatmullRomCurve3(puntos.map(([x, y, z]) => new THREE.Vector3(x, y, z)));
  return sombra(new THREE.Mesh(new THREE.TubeGeometry(curva, 28, radio, 10), mat), grupo);
}
function bola(grupo, radio, x, y, z, mat = NOGAL) {
  const malla = sombra(new THREE.Mesh(new THREE.SphereGeometry(radio, 16, 12), mat), grupo);
  malla.position.set(x, y, z);
  return malla;
}
function recorte(grupo, forma, grosor, bisel, mat, z, entrante = 0) {
  const geometria = new THREE.ExtrudeGeometry(forma, { depth: grosor, bevelEnabled: true, bevelThickness: bisel,
    bevelSize: bisel, bevelOffset: -entrante, bevelSegments: 5, curveSegments: 20 });
  if (mat !== NOGAL) telaUniforme(geometria);
  const malla = sombra(new THREE.Mesh(geometria, mat), grupo);
  malla.position.z = z;
  return malla;
}
// Respaldo con copete curvo: `a` es medio ancho, `h` la altura en el centro y `hombro` la altura en los lados.
function formaRespaldo(a, h, hombro, base = 0) {
  const f = new THREE.Shape();
  f.moveTo(-a * 0.9, base);
  f.bezierCurveTo(-a * 0.94, hombro * 0.4, -a * 1.02, hombro * 0.7, -a, hombro);
  f.bezierCurveTo(-a * 0.98, hombro + (h - hombro) * 0.9, -a * 0.5, h, 0, h);
  f.bezierCurveTo(a * 0.5, h, a * 0.98, hombro + (h - hombro) * 0.9, a, hombro);
  f.bezierCurveTo(a * 1.02, hombro * 0.7, a * 0.94, hombro * 0.4, a * 0.9, base);
  f.lineTo(-a * 0.9, base);
  return f;
}
// Madera con veta: una textura de vetas largas teñida con el color de cada pieza.
const veteados = new Map();
function veteado(color, rugosidad = 0.55, vertical = false) {
  const clave = color + rugosidad + vertical;
  if (!veteados.has(clave)) {
    const mapa = texturaVeta(vertical);
    veteados.set(clave, new THREE.MeshStandardMaterial({ color, map: mapa, bumpMap: mapa, bumpScale: 0.4, roughness: rugosidad }));
  }
  return veteados.get(clave);
}
// La madera de los muebles clásicos lleva la misma veta.
NOGAL.color.set('#8a4a2c');
NOGAL.map = NOGAL.bumpMap = texturaVeta(false);
NOGAL.bumpScale = 0.4;
function pataClasica(grupo, x, z, alto, lado, haciaAtras) {
  if (haciaAtras) curvo(grupo, [[x, alto, z], [x, alto * 0.5, z - 0.025], [x, 0.01, z - 0.075]], 0.023);
  else {
    curvo(grupo, [[x, alto, z], [x + lado * 0.022, alto * 0.72, z + 0.022], [x + lado * 0.004, alto * 0.3, z + 0.004],
      [x - lado * 0.008, alto * 0.1, z - 0.004], [x + lado * 0.012, 0.02, z + 0.014]], 0.025);
    bola(grupo, 0.03, x + lado * 0.012, 0.028, z + 0.014);
  }
}

// Lámparas de mesa: al pulsarlas se encienden y se apagan (cada una con su material y su luz).
function pantallaDeLuz(rugosidad) {
  return new THREE.MeshStandardMaterial({ color: '#f7f4ee', roughness: rugosidad, emissive: '#ffdcae', emissiveIntensity: 0.06 });
}
function encendible(grupo, malla, altura) {
  const luz = new THREE.PointLight(0xffd6a0, 0, 5, 1.7);
  luz.position.y = altura;
  grupo.add(luz);
  malla.userData.lampara = { luz, encendida: false };
}

// Piezas de las lámparas.
function torneado(grupo, perfil, mat) {
  const malla = new THREE.Mesh(new THREE.LatheGeometry(perfil.map(([radio, altura]) => new THREE.Vector2(radio, altura)), 40), mat);
  malla.castShadow = false;
  grupo.add(malla);
  return malla;
}
// Material calado (mimbre trenzado): rombos dibujados sobre fondo transparente.
function rejilla(color, vueltas, altos) {
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = 64;
  const c = lienzo.getContext('2d');
  c.strokeStyle = color;
  c.lineWidth = 7;
  for (const [x1, y1, x2, y2] of [[0, 0, 64, 64], [64, 0, 0, 64], [-32, 32, 32, 96], [32, -32, 96, 32], [32, 96, 96, 32], [-32, 32, 32, -32]]) {
    c.beginPath();
    c.moveTo(x1, y1);
    c.lineTo(x2, y2);
    c.stroke();
  }
  const textura = new THREE.CanvasTexture(lienzo);
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.repeat.set(vueltas, altos);
  textura.colorSpace = THREE.SRGBColorSpace;
  return new THREE.MeshStandardMaterial({ map: textura, alphaTest: 0.5, side: THREE.DoubleSide, roughness: 0.8,
    emissive: '#c98a3a', emissiveIntensity: 0.35 });
}
// Cortina de lágrimas de cristal: cilindro abierto con cuentas dibujadas.
let cuentas = null;
function cortina(grupo, radio, y, alto, color) {
  if (!cuentas) {
    const lienzo = document.createElement('canvas');
    lienzo.width = 32;
    lienzo.height = 32;
    const c = lienzo.getContext('2d');
    const brillo = c.createRadialGradient(13, 12, 1, 16, 16, 13);
    brillo.addColorStop(0, '#ffffff');
    brillo.addColorStop(0.6, '#e8eef4');
    brillo.addColorStop(1, '#aab4be');
    c.fillStyle = brillo;
    c.beginPath();
    c.arc(16, 16, 12.5, 0, Math.PI * 2);
    c.fill();
    cuentas = lienzo;
  }
  const textura = new THREE.CanvasTexture(cuentas);
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.repeat.set(Math.max(6, Math.round(radio * 2 * Math.PI / 0.022)), Math.max(2, Math.round(alto / 0.022)));
  textura.colorSpace = THREE.SRGBColorSpace;
  const mat = new THREE.MeshStandardMaterial({ map: textura, alphaTest: 0.4, side: THREE.DoubleSide, roughness: 0.1,
    metalness: 0.2, emissive: color, emissiveIntensity: 0.55 });
  const malla = new THREE.Mesh(new THREE.CylinderGeometry(radio, radio, alto, 48, 1, true), mat);
  malla.position.y = y + alto / 2;
  grupo.add(malla);
  const fondoMat = mat.clone();
  fondoMat.map = textura.clone();
  fondoMat.map.repeat.set(Math.max(3, Math.round(radio / 0.011)), Math.max(3, Math.round(radio / 0.011)));
  const base = new THREE.Mesh(new THREE.CircleGeometry(radio, 40), fondoMat);
  base.rotation.x = Math.PI / 2;
  base.position.y = y + 0.002;
  grupo.add(base);
}
function aro(grupo, color, radio, alto, y) {
  const malla = new THREE.Mesh(new THREE.CylinderGeometry(radio, radio, alto, 48, 1, true),
    material(color, { metalness: 0.7, roughness: 0.4, side: THREE.DoubleSide }));
  malla.position.y = y + alto / 2;
  grupo.add(malla);
}
const conoPunta = new THREE.ConeGeometry(1, 1, 4);
// Florón de escayola (o casquillo de latón) pegado al techo.
function floron(grupo, alto, radio, color = '#f1ede4') {
  cilindro(grupo, color, radio, 0.02, radio, 0, alto - 0.02, 0, color === '#f1ede4' ? undefined : { metalness: 0.7, roughness: 0.4 });
  cilindro(grupo, color, radio * 0.6, 0.02, radio * 0.6, 0, alto - 0.04, 0, color === '#f1ede4' ? undefined : { metalness: 0.7, roughness: 0.4 });
}
function cadena(grupo, desde, hasta) {
  const eslabon = 0.034;
  const total = Math.floor((hasta - desde) / (eslabon * 0.8));
  for (let i = 0; i < total; i++) {
    const anilla = new THREE.Mesh(anillaCadena, material('#3d3524', { metalness: 0.6, roughness: 0.5 }));
    anilla.scale.set(0.5, 1, 1);
    anilla.position.y = desde + eslabon / 2 + i * eslabon * 0.8;
    anilla.rotation.y = i % 2 ? Math.PI / 2 : 0;
    grupo.add(anilla);
  }
}
const anillaCadena = new THREE.TorusGeometry(0.014, 0.0028, 6, 14);
function bombilla(grupo, radio, y, color) {
  const malla = new THREE.Mesh(esfera, new THREE.MeshBasicMaterial({ color }));
  malla.scale.setScalar(radio);
  malla.position.y = y;
  grupo.add(malla);
}
let rosas = null;
function texturaRosas() {
  if (rosas) return rosas;
  const lienzo = document.createElement('canvas');
  lienzo.width = 256;
  lienzo.height = 128;
  const c = lienzo.getContext('2d');
  c.fillStyle = '#ffffff';
  c.fillRect(0, 0, 256, 128);
  // Ramos de rosas grabados: espirales y hojas en gris suave.
  c.strokeStyle = 'rgba(120,120,115,0.55)';
  c.fillStyle = 'rgba(150,150,145,0.35)';
  c.lineWidth = 1.2;
  for (let ramo = 0; ramo < 4; ramo++) {
    const cx = 32 + ramo * 64;
    for (const [dx, dy, r] of [[0, -8, 9], [-11, 6, 7], [10, 8, 7]]) {
      c.beginPath();
      for (let t = 0; t < 14; t += 0.3) c.lineTo(cx + dx + Math.cos(t) * r * t / 14, 60 + dy + Math.sin(t) * r * t / 14);
      c.stroke();
    }
    for (const [dx, dy, giro] of [[-18, -6, 0.6], [18, -4, -0.6], [-6, 22, 1.4], [8, 24, 1.8]]) {
      c.beginPath();
      c.ellipse(cx + dx, 60 + dy, 7, 3, giro, 0, Math.PI * 2);
      c.fill();
      c.stroke();
    }
    c.beginPath();
    c.moveTo(cx, 70);
    c.lineTo(cx + 2, 96);
    c.stroke();
  }
  rosas = new THREE.CanvasTexture(lienzo);
  rosas.wrapS = THREE.RepeatWrapping;
  rosas.repeat.set(2, 1);
  rosas.colorSpace = THREE.SRGBColorSpace;
  return rosas;
}

// Silla clásica del comedor: respaldo calado recortado en una sola pieza de madera.
let piezasSilla = null;
function silla() {
  if (piezasSilla) return piezasSilla;
  const r = new THREE.Shape();
  r.moveTo(-0.175, 0);
  r.bezierCurveTo(-0.2, 0.16, -0.25, 0.3, -0.245, 0.44);
  r.bezierCurveTo(-0.24, 0.56, -0.17, 0.61, -0.09, 0.585);
  r.bezierCurveTo(-0.06, 0.615, 0.06, 0.615, 0.09, 0.585);
  r.bezierCurveTo(0.17, 0.61, 0.24, 0.56, 0.245, 0.44);
  r.bezierCurveTo(0.25, 0.3, 0.2, 0.16, 0.175, 0);
  r.lineTo(-0.175, 0);
  // Huecos a los lados de la pala central.
  for (const l of [-1, 1]) {
    const h = new THREE.Path();
    h.moveTo(l * 0.05, 0.1);
    h.bezierCurveTo(l * 0.06, 0.2, l * 0.125, 0.24, l * 0.115, 0.33);
    h.bezierCurveTo(l * 0.105, 0.42, l * 0.04, 0.43, l * 0.06, 0.5);
    h.bezierCurveTo(l * 0.1, 0.55, l * 0.19, 0.545, l * 0.2, 0.44);
    h.bezierCurveTo(l * 0.205, 0.32, l * 0.165, 0.2, l * 0.145, 0.1);
    h.lineTo(l * 0.05, 0.1);
    r.holes.push(h);
  }
  // Calados de la pala: óvalo central y dos ventanitas.
  const ovalo = new THREE.Path();
  ovalo.absellipse(0, 0.315, 0.062, 0.085, 0, Math.PI * 2);
  r.holes.push(ovalo);
  for (const [y1, y2, a1, a2] of [[0.13, 0.2, 0.018, 0.03], [0.43, 0.49, 0.03, 0.022]]) {
    const v = new THREE.Path();
    v.moveTo(-a1, y1);
    v.lineTo(a1, y1);
    v.lineTo(a2, y2);
    v.lineTo(-a2, y2);
    v.lineTo(-a1, y1);
    r.holes.push(v);
  }
  const respaldo = new THREE.ExtrudeGeometry(r, { depth: 0.022, bevelEnabled: true, bevelThickness: 0.006, bevelSize: 0.006, bevelSegments: 3, curveSegments: 14 });
  respaldo.translate(0, 0, -0.011);
  // Asiento: trapecio de esquinas redondas, más ancho por delante.
  const a = new THREE.Shape();
  a.moveTo(-0.19, -0.2);
  a.lineTo(0.19, -0.2);
  a.bezierCurveTo(0.23, -0.2, 0.25, 0.0, 0.25, 0.14);
  a.bezierCurveTo(0.25, 0.24, 0.12, 0.26, 0, 0.26);
  a.bezierCurveTo(-0.12, 0.26, -0.25, 0.24, -0.25, 0.14);
  a.bezierCurveTo(-0.25, 0.0, -0.23, -0.2, -0.19, -0.2);
  const marco = new THREE.ExtrudeGeometry(a, { depth: 0.05, bevelEnabled: false, curveSegments: 12 });
  marco.rotateX(Math.PI / 2);
  const cojin = new THREE.ExtrudeGeometry(a, { depth: 0.02, bevelEnabled: true, bevelThickness: 0.03, bevelSize: 0.022, bevelOffset: -0.03, bevelSegments: 5, curveSegments: 12 });
  cojin.rotateX(Math.PI / 2);
  // Pata cabriolé: curva en S que acaba en un pie.
  const curva = new THREE.CatmullRomCurve3([new THREE.Vector3(0, 0.42, 0), new THREE.Vector3(0.012, 0.33, 0.012),
    new THREE.Vector3(0.004, 0.18, 0.004), new THREE.Vector3(-0.012, 0.06, -0.012), new THREE.Vector3(0.004, 0.012, 0.004)]);
  const pata = new THREE.TubeGeometry(curva, 16, 0.017, 8);
  // Tela de flores del asiento.
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = 128;
  const c = lienzo.getContext('2d');
  c.fillStyle = '#e3d2ae';
  c.fillRect(0, 0, 128, 128);
  let semilla = 5;
  const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
  c.strokeStyle = '#a58a5e';
  c.lineWidth = 1;
  for (let i = 0; i < 9; i++) {
    const x = azar() * 128;
    const y = azar() * 128;
    c.beginPath();
    c.moveTo(x, y);
    c.bezierCurveTo(x + 14, y - 10, x + 20, y + 12, x + 34, y + 2);
    c.stroke();
    c.fillStyle = ['#a8323a', '#a8323a', '#5d6f9c'][i % 3];
    for (let p = 0; p < 5; p++) {
      c.beginPath();
      c.arc(x + 34 + Math.cos(p * 1.257) * 3.2, y + 2 + Math.sin(p * 1.257) * 3.2, 2.1, 0, Math.PI * 2);
      c.fill();
    }
    c.fillStyle = '#8a7a4a';
    c.beginPath();
    c.ellipse(x + 14, y - 4, 4, 1.8, 0.6, 0, Math.PI * 2);
    c.fill();
  }
  const flores = new THREE.CanvasTexture(lienzo);
  flores.wrapS = flores.wrapT = THREE.RepeatWrapping;
  flores.repeat.set(5, 5);
  flores.colorSpace = THREE.SRGBColorSpace;
  piezasSilla = { respaldo, marco, cojin, pata, tela: new THREE.MeshStandardMaterial({ map: flores, roughness: 1 }) };
  return piezasSilla;
}
function malla(grupo, geometria, mat, x = 0, y = 0, z = 0) {
  const m = new THREE.Mesh(geometria, mat);
  m.position.set(x, y, z);
  m.castShadow = true;
  m.receiveShadow = true;
  grupo.add(m);
  return m;
}
// Forma de rectángulo con las esquinas redondeadas, tumbada en el suelo.
function tablero(ancho, fondo, radio, grosor, bisel = 0.004) {
  const f = new THREE.Shape();
  const x = ancho / 2;
  const z = fondo / 2;
  f.moveTo(-x + radio, -z);
  f.lineTo(x - radio, -z);
  f.quadraticCurveTo(x, -z, x, -z + radio);
  f.lineTo(x, z - radio);
  f.quadraticCurveTo(x, z, x - radio, z);
  f.lineTo(-x + radio, z);
  f.quadraticCurveTo(-x, z, -x, z - radio);
  f.lineTo(-x, -z + radio);
  f.quadraticCurveTo(-x, -z, -x + radio, -z);
  const g = new THREE.ExtrudeGeometry(f, { depth: grosor, bevelEnabled: bisel > 0, bevelThickness: bisel, bevelSize: bisel, bevelSegments: 2, curveSegments: 10 });
  g.rotateX(-Math.PI / 2);
  return g;
}
// Puerta de cuarterón de los muebles del comedor: marco claro y panel oscuro.
const CEREZO = '#7b3f25';
const MOLDURA = '#b27a48';
function tiradorBronce(grupo, x, y, z) {
  pieza(grupo, '#4a3a22', 0.09, 0.012, 0.012, x, y, z + 0.012, { metalness: 0.6, roughness: 0.45 });
  pieza(grupo, '#4a3a22', 0.12, 0.022, 0.004, x, y - 0.005, z + 0.003, { metalness: 0.6, roughness: 0.45 });
}
function cajonComedor(grupo, color, ancho, alto, x, y, z, curvo) {
  const cajon = new THREE.Group();
  if (curvo) blando(cajon, color, ancho, alto, 0.04, 0, 0, 0, 0.018);
  else {
    pieza(cajon, MOLDURA, ancho, alto, 0.018, 0, 0, 0);
    pieza(cajon, color, ancho - 0.05, alto - 0.05, 0.008, 0, 0.025, 0.011);
  }
  for (const lado of ancho > 0.5 ? [-ancho / 4, ancho / 4] : [0]) tiradorBronce(cajon, lado, alto / 2, curvo ? 0.02 : 0.014);
  pieza(cajon, '#8a5a36', ancho - 0.04, alto - 0.03, 0.36, 0, 0.01, -0.19);
  cajon.position.set(x, y, z);
  grupo.add(movil(cajon, 'position.z', z, z + 0.28));
}

// Objetos pequeños con detalle: escritorio, libros y corcho. Cada textura se pinta una vez en un lienzo.
function lienzo2(ancho, alto) {
  const lienzo = document.createElement('canvas');
  lienzo.width = ancho;
  lienzo.height = alto;
  return [lienzo, lienzo.getContext('2d')];
}
function pintada(lienzo) {
  const textura = new THREE.CanvasTexture(lienzo);
  textura.colorSpace = THREE.SRGBColorSpace;
  textura.anisotropy = 8;
  return textura;
}
// Caja de cantos redondos con un material ya hecho (`y` es la base).
function rb(grupo, mat, ancho, alto, fondo, x, y, z, radio = 0.003, tramos = 4) {
  const malla = new THREE.Mesh(new RoundedBoxGeometry(ancho, alto, fondo, tramos, Math.min(radio, ancho / 2, alto / 2, fondo / 2)), mat);
  malla.position.set(x, y + alto / 2, z);
  malla.castShadow = true;
  malla.receiveShadow = true;
  grupo.add(malla);
  return malla;
}
function rosca(grupo, mat, radio, alto, x, y, z, eje = 'y', lados = 24) {
  const malla = new THREE.Mesh(new THREE.CylinderGeometry(radio, radio, alto, lados), mat);
  if (eje === 'x') malla.rotation.z = Math.PI / 2;
  if (eje === 'z') malla.rotation.x = Math.PI / 2;
  malla.position.set(x, y, z);
  malla.castShadow = true;
  grupo.add(malla);
  return malla;
}
function cable(grupo, puntos, radio, mat) {
  const curva = new THREE.CatmullRomCurve3(puntos.map(([x, y, z]) => new THREE.Vector3(x, y, z)));
  const malla = new THREE.Mesh(new THREE.TubeGeometry(curva, 40, radio, 8), mat);
  malla.castShadow = true;
  grupo.add(malla);
  return malla;
}
// Tela de altavoz (trama de puntos) y rótulo pequeño serigrafiado.
function telaAltavoz(rx = 8, ry = 8) {
  const [lienzo, c] = lienzo2(32, 32);
  c.fillStyle = '#1b1b1e';
  c.fillRect(0, 0, 32, 32);
  c.fillStyle = '#35353b';
  for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) {
    c.beginPath();
    c.arc(x * 8 + (y % 2 ? 6 : 2), y * 8 + 4, 1.6, 0, 7);
    c.fill();
  }
  const textura = pintada(lienzo);
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.repeat.set(rx, ry);
  return new THREE.MeshStandardMaterial({ map: textura, roughness: 1 });
}
function marca(grupo, texto, ancho, alto, x, y, z, color = '#c9c9cc', giroY = 0) {
  const [lienzo, c] = lienzo2(256, Math.max(16, Math.round(256 * alto / ancho)));
  c.fillStyle = color;
  c.font = `700 ${Math.round(lienzo.height * 0.8)}px sans-serif`;
  c.textAlign = 'center';
  c.textBaseline = 'middle';
  c.fillText(texto, 128, lienzo.height / 2, 250);
  const malla = new THREE.Mesh(new THREE.PlaneGeometry(ancho, alto), new THREE.MeshBasicMaterial({ map: pintada(lienzo), transparent: true }));
  malla.position.set(x, y, z);
  malla.rotation.y = giroY;
  grupo.add(malla);
  return malla;
}
const luzPropia = (color) => new THREE.MeshBasicMaterial({ color });
const plasticoNegro = () => material('#131315', { roughness: 0.5 });
const aluminio = () => material('#2a2b2f', { roughness: 0.35, metalness: 0.8 });

// Mando DualSense: modelo «PS5 Controller» de Taohid Animation (CC BY 4.0,
// https://sketchfab.com/3d-models/ps5-controller-b7bb9c5102a04cb0b1966c6d02bad7d6),
// simplificado, sin texturas de relieve y con la carcasa en violeta.
let piezasMando = null;
function modeloMando() {
  if (piezasMando) return piezasMando;
  const d = datosMando;
  const largo = new DataView(d.buffer, d.byteOffset, 4).getUint32(0, true);
  const cab = JSON.parse(new TextDecoder().decode(d.subarray(4, 4 + largo)));
  const base = d.byteOffset + 4 + largo + ((4 - (largo % 4)) % 4);
  const trozo = (desde, bytes) => d.buffer.slice(base + desde, base + desde + bytes);
  const escala = cab.escala * 0.16 / 5.2652;
  const imagen = (url) => {
    const textura = new THREE.TextureLoader().load(url);
    textura.colorSpace = THREE.SRGBColorSpace;
    textura.flipY = false;
    textura.anisotropy = 8;
    return textura;
  };
  const violeta = '#7458c8';
  const propios = {
    VRayMtl55: { color: '#6a4fba', roughness: 0.5 },
    front_body: { color: violeta, roughness: 0.42 },
    'Material.002': { color: '#b9a8ee', roughness: 0.3 },
    'Material.009': { color: '#b9a8ee', roughness: 0.4 },
    'Material.007': { color: '#b9a8ee', roughness: 0.4 },
    material: { map: imagen(botonesMando), roughness: 0.3 },
    1001: { map: imagen(simbolosMando), transparent: true, roughness: 0.5, polygonOffset: true, polygonOffsetFactor: -2 },
  };
  piezasMando = cab.partes.map((parte) => {
    const geometria = new THREE.BufferGeometry();
    const enteros = new Int16Array(trozo(parte.v, parte.n * 6));
    const posiciones = new Float32Array(enteros.length);
    for (let i = 0; i < enteros.length; i++) posiciones[i] = enteros[i] * escala;
    geometria.setAttribute('position', new THREE.BufferAttribute(posiciones, 3));
    geometria.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(trozo(parte.nn, parte.n * 3)), 3, true));
    if (parte.uv >= 0) geometria.setAttribute('uv', new THREE.BufferAttribute(new Uint16Array(trozo(parte.uv, parte.n * 4)), 2, true));
    geometria.setIndex(new THREE.BufferAttribute(parte.g === 4 ? new Uint32Array(trozo(parte.ind, parte.i * 4)) : new Uint16Array(trozo(parte.ind, parte.i * 2)), 1));
    const luz = parte.luz[2] > 0.5;
    const mat = luz ? new THREE.MeshBasicMaterial({ color: '#5aa2ff' })
      : new THREE.MeshStandardMaterial({ color: new THREE.Color(...parte.color), roughness: Math.max(parte.rug, 0.25), metalness: Math.min(parte.metal, 0.3), ...(propios[parte.m] || {}) });
    return [geometria, mat];
  });
  return piezasMando;
}

// ---------- Libros ----------
let cantoPaginas = null;
function paginas() {
  if (cantoPaginas) return cantoPaginas;
  const [lienzo, c] = lienzo2(64, 256);
  c.fillStyle = '#f1e9d6';
  c.fillRect(0, 0, 64, 256);
  for (let i = 0; i < 64; i += 2) {
    c.fillStyle = i % 6 ? 'rgba(150,135,105,0.28)' : 'rgba(120,105,80,0.5)';
    c.fillRect(i, 0, 1, 256);
  }
  cantoPaginas = new THREE.MeshStandardMaterial({ map: pintada(lienzo), roughness: 0.95 });
  return cantoPaginas;
}
// Libro suelto con tapas que sobresalen, lomo curvo, bloque de páginas y cabezadas.
// Se modela de pie (lomo hacia +z) y, si va tumbado, se acuesta entero.
function libro(nombre, grosor, alto, fondo, tumbado, color, lomo, tapa, contra) {
  return {
    nombre, sobremesa: true,
    ancho: tumbado ? alto : grosor, fondo, alto: tumbado ? grosor : alto,
    construir(grupo) {
      const cuerpo = new THREE.Group();
      const [l1, c1] = lienzo2(128, 768);
      lomo(c1, 128, 768);
      const [l2, c2] = lienzo2(512, 768);
      tapa(c2, 512, 768);
      const [l3, c3] = lienzo2(512, 768);
      (contra || tapa)(c3, 512, 768);
      const liso = new THREE.MeshStandardMaterial({ color, roughness: 0.55 });
      const mate = (lienzo) => new THREE.MeshStandardMaterial({ map: pintada(lienzo), roughness: 0.5 });
      const carton = 0.0022;
      // Bloque de páginas, algo metido respecto a las tapas.
      const hojas = paginas();
      const bloque = new THREE.Mesh(cubo, [hojas, hojas, hojas, hojas, hojas, hojas]);
      bloque.scale.set(grosor - carton * 2, alto - 0.006, fondo - 0.009);
      bloque.position.set(0, alto / 2, -0.0015);
      cuerpo.add(bloque);
      // Tapas: portada en +x y contraportada en -x.
      for (const [lado, mat] of [[1, mate(l2)], [-1, mate(l3)]]) {
        const hoja = new THREE.Mesh(cubo, lado > 0 ? [mat, liso, liso, liso, liso, liso] : [liso, mat, liso, liso, liso, liso]);
        hoja.scale.set(carton, alto, fondo - 0.004);
        hoja.position.set(lado * (grosor / 2 - carton / 2), alto / 2, -0.002);
        hoja.castShadow = true;
        cuerpo.add(hoja);
      }
      // Lomo curvo con su dibujo y las cabezadas de tela arriba y abajo.
      const arco = new THREE.CylinderGeometry(grosor * 0.62, grosor * 0.62, alto, 16, 1, true, -0.94, 1.88);
      const uv = arco.attributes.uv;
      for (let i = 0; i < uv.count; i++) uv.setX(i, 1 - uv.getX(i));
      const curva = new THREE.Mesh(arco, mate(l1));
      curva.material.side = THREE.DoubleSide;
      curva.position.set(0, alto / 2, fondo / 2 - grosor * 0.62 + 0.0005);
      curva.castShadow = true;
      cuerpo.add(curva);
      for (const y of [0.004, alto - 0.004]) {
        const cabezada = new THREE.Mesh(cubo, material('#b33a3a', { roughness: 0.9 }));
        cabezada.scale.set(grosor - carton * 2.4, 0.002, 0.004);
        cabezada.position.set(0, y, fondo / 2 - 0.007);
        cuerpo.add(cabezada);
      }
      if (tumbado) {
        cuerpo.rotation.z = -Math.PI / 2;
        cuerpo.position.set(-alto / 2, grosor / 2, 0);
      }
      grupo.add(cuerpo);
    },
  };
}
function dunas(c, w, h, tono1, tono2) {
  const cielo = c.createLinearGradient(0, 0, 0, h);
  cielo.addColorStop(0, '#0c0b10');
  cielo.addColorStop(0.5, '#1c1320');
  cielo.addColorStop(0.72, tono1);
  cielo.addColorStop(1, tono2);
  c.fillStyle = cielo;
  c.fillRect(0, 0, w, h);
  c.fillStyle = '#ffb45e';
  c.beginPath();
  c.arc(w * 0.5, h * 0.6, w * 0.17, 0, Math.PI * 2);
  c.fill();
  c.fillStyle = 'rgba(255,220,170,0.25)';
  c.beginPath();
  c.arc(w * 0.5, h * 0.6, w * 0.24, 0, Math.PI * 2);
  c.fill();
  for (const [y, tono] of [[0.7, '#7a2f3a'], [0.78, '#4a1c2c'], [0.88, '#1c0f18']]) {
    c.fillStyle = tono;
    c.beginPath();
    c.moveTo(0, h);
    c.lineTo(0, h * y);
    c.bezierCurveTo(w * 0.25, h * (y - 0.07), w * 0.45, h * (y + 0.06), w * 0.7, h * (y - 0.03));
    c.bezierCurveTo(w * 0.85, h * (y - 0.07), w * 0.95, h * y, w, h * (y - 0.02));
    c.lineTo(w, h);
    c.fill();
  }
}
function tapaDune(titulo) {
  return (c, w, h) => {
    dunas(c, w, h, '#b23a4e', '#f08a3a');
    c.textAlign = 'center';
    c.fillStyle = '#e9e2d4';
    c.font = '600 30px sans-serif';
    c.fillText('FRANK HERBERT', w / 2, 70);
    const trazo = c.createLinearGradient(0, 110, 0, 260);
    trazo.addColorStop(0, '#ff4f8a');
    trazo.addColorStop(1, '#ffa03c');
    c.strokeStyle = trazo;
    c.lineWidth = 9;
    c.lineJoin = 'round';
    c.font = '700 150px sans-serif';
    c.strokeText('DUNE', w / 2, 250);
    if (titulo) {
      c.fillStyle = '#f2b98a';
      c.font = '600 34px sans-serif';
      c.fillText(titulo, w / 2, 120);
    }
    c.fillStyle = '#e9e2d4';
    c.font = '600 20px sans-serif';
    c.fillText('DEBOLSILLO', w / 2, h - 30);
  };
}
function contraDune(c, w, h) {
  dunas(c, w, h, '#5a2436', '#a3502c');
  c.fillStyle = 'rgba(233,226,212,0.85)';
  for (let i = 0; i < 16; i++) c.fillRect(60, 110 + i * 24, i % 5 === 4 ? 240 : 392, 8);
  c.fillStyle = '#f4f2ee';
  c.fillRect(w - 150, h - 110, 100, 60);
  c.fillStyle = '#111';
  for (let i = 0; i < 22; i++) c.fillRect(w - 142 + i * 4, h - 104, i % 3 ? 2 : 3, 44);
}
function lomoDune(titulo) {
  return (c, w, h) => {
    c.fillStyle = '#0d0c10';
    c.fillRect(0, 0, w, h);
    c.save();
    c.translate(w / 2, 0);
    c.rotate(Math.PI / 2);
    c.textBaseline = 'middle';
    c.fillStyle = '#e9e2d4';
    c.font = '600 22px sans-serif';
    c.fillText('FRANK HERBERT', 30, 0);
    if (titulo) {
      c.fillStyle = '#f2a070';
      c.font = '600 26px sans-serif';
      c.fillText(titulo, 250, 0);
    }
    const trazo = c.createLinearGradient(400, 0, 690, 0);
    trazo.addColorStop(0, '#ff4f8a');
    trazo.addColorStop(1, '#ffa03c');
    c.strokeStyle = trazo;
    c.lineWidth = 7;
    c.lineJoin = 'round';
    c.font = '700 104px sans-serif';
    c.strokeText('DUNE', titulo ? 440 : 400, 6);
    c.restore();
    c.strokeStyle = '#e9e2d4';
    c.lineWidth = 3;
    c.strokeRect(w / 2 - 14, h - 50, 28, 24);
  };
}
function dragon(c, w, h) {
  const fondo = c.createLinearGradient(0, 0, w, h);
  fondo.addColorStop(0, '#1c2350');
  fondo.addColorStop(0.5, '#6a2a52');
  fondo.addColorStop(1, '#c9772e');
  c.fillStyle = fondo;
  c.fillRect(0, 0, w, h);
  // Dragón en silueta: cuerpo sinuoso, alas y llamarada.
  c.fillStyle = 'rgba(12,10,24,0.82)';
  c.beginPath();
  c.moveTo(w * 0.2, h * 0.78);
  c.bezierCurveTo(w * 0.1, h * 0.5, w * 0.5, h * 0.62, w * 0.46, h * 0.42);
  c.bezierCurveTo(w * 0.44, h * 0.32, w * 0.6, h * 0.26, w * 0.7, h * 0.32);
  c.lineTo(w * 0.8, h * 0.3);
  c.lineTo(w * 0.72, h * 0.37);
  c.bezierCurveTo(w * 0.6, h * 0.36, w * 0.58, h * 0.46, w * 0.6, h * 0.56);
  c.bezierCurveTo(w * 0.62, h * 0.72, w * 0.36, h * 0.66, w * 0.3, h * 0.82);
  c.fill();
  c.beginPath();
  c.moveTo(w * 0.48, h * 0.46);
  c.lineTo(w * 0.1, h * 0.26);
  c.lineTo(w * 0.24, h * 0.42);
  c.lineTo(w * 0.08, h * 0.44);
  c.lineTo(w * 0.3, h * 0.54);
  c.fill();
  c.beginPath();
  c.moveTo(w * 0.56, h * 0.46);
  c.lineTo(w * 0.94, h * 0.4);
  c.lineTo(w * 0.8, h * 0.5);
  c.lineTo(w * 0.92, h * 0.58);
  c.lineTo(w * 0.6, h * 0.58);
  c.fill();
  const fuego = c.createLinearGradient(w * 0.78, 0, w, 0);
  fuego.addColorStop(0, '#ffd27a');
  fuego.addColorStop(1, 'rgba(255,120,40,0)');
  c.fillStyle = fuego;
  c.beginPath();
  c.moveTo(w * 0.79, h * 0.3);
  c.quadraticCurveTo(w * 0.95, h * 0.2, w, h * 0.24);
  c.quadraticCurveTo(w * 0.92, h * 0.3, w * 0.8, h * 0.33);
  c.fill();
}
const LIBROS = {
  libro_dune: libro('Dune', 0.044, 0.23, 0.15, false, '#0d0c10', lomoDune(''), tapaDune(''), contraDune),
  libro_mesias_dune: libro('El mesías de Dune', 0.03, 0.23, 0.15, false, '#0d0c10', lomoDune('EL MESÍAS DE'), tapaDune('EL MESÍAS DE'), contraDune),
  libro_hijos_dune: libro('Hijos de Dune', 0.037, 0.23, 0.15, false, '#0d0c10', lomoDune('HIJOS DE'), tapaDune('HIJOS DE'), contraDune),
  libro_danza_dragones: libro('Danza de dragones II', 0.046, 0.235, 0.155, true, '#232a58', (c, w, h) => {
    const fondo = c.createLinearGradient(0, 0, 0, h);
    fondo.addColorStop(0, '#3c5f9a');
    fondo.addColorStop(0.5, '#7a3550');
    fondo.addColorStop(1, '#232a58');
    c.fillStyle = fondo;
    c.fillRect(0, 0, w, h);
    c.save();
    c.translate(w / 2, 0);
    c.rotate(Math.PI / 2);
    c.textBaseline = 'middle';
    c.fillStyle = '#f1ead8';
    c.font = '700 38px serif';
    c.fillText('DANZA DE DRAGONES  II', 150, 0);
    c.font = '600 22px serif';
    c.fillText('GEORGE R.R. MARTIN', 20, -30);
    c.fillText('CANCIÓN DE HIELO Y FUEGO', 20, 30);
    c.restore();
  }, (c, w, h) => {
    dragon(c, w, h);
    c.fillStyle = '#f1ead8';
    c.textAlign = 'center';
    c.font = '600 28px serif';
    c.fillText('GEORGE R.R. MARTIN', w / 2, 60);
    c.font = '700 58px serif';
    c.fillText('DANZA DE', w / 2, h - 150);
    c.fillText('DRAGONES', w / 2, h - 90);
    c.font = '600 22px serif';
    c.fillText('CANCIÓN DE HIELO Y FUEGO · 5', w / 2, h - 40);
  }, (c, w, h) => {
    dragon(c, w, h);
    c.fillStyle = 'rgba(12,10,24,0.55)';
    c.fillRect(50, 90, w - 100, 330);
    c.fillStyle = 'rgba(241,234,216,0.85)';
    for (let i = 0; i < 12; i++) c.fillRect(74, 120 + i * 24, i % 4 === 3 ? 200 : 360, 8);
  }),
};

// Tablero de corcho con el póster y las pegatinas.
function texturaCorcho() {
  const [lienzo, c] = lienzo2(900, 600);
  c.fillStyle = '#c99a5b';
  c.fillRect(0, 0, 900, 600);
  let semilla = 3;
  const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 9000; i++) {
    c.fillStyle = ['#b98848', '#d8ad70', '#a87839', '#c08f50'][i % 4];
    c.fillRect(azar() * 900, azar() * 600, 2 + azar() * 3, 2 + azar() * 3);
  }
  // Póster apaisado de los dos jugadores, abajo.
  c.fillStyle = '#16151a';
  c.fillRect(0, 330, 770, 270);
  c.fillStyle = '#f4f2ee';
  c.fillRect(0, 366, 770, 198);
  const jugador = (x, pelo, numero, balonX, balonY) => {
    c.fillStyle = '#17161b';
    c.beginPath();
    c.moveTo(x - 62, 600);
    c.lineTo(x - 70, 470);
    c.quadraticCurveTo(x, 440, x + 70, 470);
    c.lineTo(x + 62, 600);
    c.fill();
    c.fillStyle = '#f0c9a4';
    c.fillRect(x - 13, 440, 26, 26);
    c.beginPath();
    c.arc(x, 418, 32, 0, Math.PI * 2);
    c.fill();
    c.fillStyle = pelo;
    c.beginPath();
    c.arc(x, 408, 34, Math.PI, Math.PI * 2);
    c.fill();
    c.fillStyle = '#f4f2ee';
    c.textAlign = 'center';
    c.font = '700 20px sans-serif';
    c.fillText('MSBY', x, 505);
    c.font = '700 44px sans-serif';
    c.fillText(numero, x, 552);
    c.strokeStyle = '#e07a2a';
    c.lineWidth = 5;
    for (const d of [0, 12, 24]) {
      c.beginPath();
      c.moveTo(x + 20 + d, 575);
      c.lineTo(x + 38 + d, 600);
      c.stroke();
    }
    c.fillStyle = '#f7f5f0';
    c.beginPath();
    c.arc(balonX, balonY, 24, 0, Math.PI * 2);
    c.fill();
    c.strokeStyle = '#c23b3b';
    c.lineWidth = 6;
    c.beginPath();
    c.arc(balonX, balonY, 15, 0.3, 2.2);
    c.stroke();
    c.strokeStyle = '#2f8a57';
    c.beginPath();
    c.arc(balonX, balonY, 15, 3.3, 5.3);
    c.stroke();
  };
  jugador(120, '#1d1a1c', '15', 215, 440);
  jugador(520, '#e58a2e', '13', 470, 545);
  // Papeles y pegatinas.
  const papel = (x, y, w, h, giro, color, pintar) => {
    c.save();
    c.translate(x, y);
    c.rotate(giro);
    c.fillStyle = 'rgba(0,0,0,0.25)';
    c.fillRect(-w / 2 + 3, -h / 2 + 4, w, h);
    c.fillStyle = color;
    c.fillRect(-w / 2, -h / 2, w, h);
    if (pintar) pintar();
    c.restore();
  };
  papel(700, 70, 260, 150, -0.05, '#1b1a1f', () => {
    c.fillStyle = '#c8312f';
    c.fillRect(-20, -75, 110, 150);
    c.fillStyle = '#f4f2ee';
    c.font = '700 26px sans-serif';
    c.textAlign = 'center';
    c.fillText('FANTASÍAS', 0, 8);
    c.font = '600 12px sans-serif';
    c.fillText('MARATÓN NOCTURNO', 0, 30);
  });
  papel(520, 270, 120, 62, -0.18, '#f6f8fa', () => {
    c.fillStyle = '#2d86c8';
    c.font = 'italic 700 26px serif';
    c.textAlign = 'center';
    c.fillText('aquatic', 0, 8);
  });
  papel(760, 300, 140, 170, 0.03, '#f3efe6', () => {
    c.strokeStyle = '#4a4640';
    c.lineWidth = 2;
    c.beginPath();
    c.arc(-10, 0, 34, 0, Math.PI * 2);
    c.moveTo(20, -20);
    c.quadraticCurveTo(60, -50, 30, 10);
    c.moveTo(-40, 30);
    c.quadraticCurveTo(0, 70, 45, 40);
    c.stroke();
  });
  papel(170, 250, 60, 80, 0, '#e9dcc0');
  papel(120, 70, 80, 40, 0.04, '#2a3a3a', () => {
    c.fillStyle = '#c8312f';
    c.fillRect(-20, -12, 40, 24);
  });
  papel(40, 90, 34, 34, -0.1, '#f4f2ee');
  papel(845, 565, 40, 36, 0, '#f4f2ee', () => {
    c.fillStyle = '#c8312f';
    c.fillRect(-14, 2, 28, 8);
  });
  return pintada(lienzo);
}


// ---------- Pantallas ----------
function pantalla(grupo, pintar, ancho, alto, x, y, z) {
  const [lienzo, c] = lienzo2(1024, 576);
  c.scale(2, 2);
  pintar(c);
  const mapa = pintada(lienzo);
  const malla = new THREE.Mesh(new THREE.PlaneGeometry(ancho, alto),
    new THREE.MeshPhysicalMaterial({ map: mapa, emissive: '#ffffff', emissiveMap: mapa, emissiveIntensity: 0.8, roughness: 0.25, clearcoat: 0.6, clearcoatRoughness: 0.2 }));
  malla.position.set(x, y, z);
  grupo.add(malla);
}
function barraTareas(c) {
  c.fillStyle = '#16191c';
  c.fillRect(0, 272, 512, 16);
  const iconos = ['#3b8bea', '#f0f0f0', '#e8b33c', '#35a853', '#d9534f', '#7c5cd6', '#2bb6c8', '#f08a3c'];
  iconos.forEach((color, i) => {
    c.fillStyle = color;
    c.fillRect(196 + i * 15, 276, 9, 9);
  });
  c.fillStyle = '#c9cdd0';
  c.font = '6px sans-serif';
  c.textAlign = 'right';
  c.fillText('14:17', 506, 280);
  c.fillText('16/11/2026', 506, 286);
  c.textAlign = 'left';
}
function pantallaChat(c) {
  c.fillStyle = '#111b21';
  c.fillRect(0, 0, 512, 288);
  c.fillStyle = '#1a2329';
  c.fillRect(0, 0, 24, 272);
  c.fillStyle = '#161f25';
  c.fillRect(24, 0, 170, 272);
  c.fillStyle = '#e9edef';
  c.font = '700 11px sans-serif';
  c.fillText('Chats', 34, 20);
  c.fillStyle = '#222e35';
  c.fillRect(32, 28, 152, 12);
  const colores = ['#4c8bd6', '#e0a13c', '#d86a8a', '#57b58a', '#b7714a', '#8a6ad0', '#d8c04c', '#5ac0c8'];
  colores.forEach((color, i) => {
    if (i === 2) {
      c.fillStyle = '#2a3942';
      c.fillRect(24, 48 + i * 27, 170, 27);
    }
    c.fillStyle = color;
    c.beginPath();
    c.arc(42, 62 + i * 27, 9, 0, Math.PI * 2);
    c.fill();
    c.fillStyle = '#e9edef';
    c.fillRect(58, 55 + i * 27, 46 + (i * 23) % 44, 4);
    c.fillStyle = '#7d8a91';
    c.fillRect(58, 65 + i * 27, 70 + (i * 31) % 40, 3);
    c.fillRect(170, 55 + i * 27, 14, 3);
  });
  // Fondo del chat con su dibujo tenue y los globos.
  c.fillStyle = '#0b141a';
  c.fillRect(194, 0, 318, 272);
  c.fillStyle = 'rgba(255,255,255,0.03)';
  for (let i = 0; i < 90; i++) c.fillRect(200 + (i * 53) % 300, 24 + (i * 37) % 236, 6, 6);
  c.fillStyle = '#1a2329';
  c.fillRect(194, 0, 318, 22);
  c.fillStyle = '#d86a8a';
  c.beginPath();
  c.arc(208, 11, 7, 0, Math.PI * 2);
  c.fill();
  c.fillStyle = '#e9edef';
  c.fillRect(222, 8, 50, 5);
  for (let i = 0; i < 9; i++) {
    const propio = i % 3 === 1;
    const w = 50 + (i * 37) % 110;
    c.fillStyle = propio ? '#005c4b' : '#202c33';
    const x = propio ? 500 - w : 204;
    c.beginPath();
    c.roundRect(x, 30 + i * 25, w, 18, 4);
    c.fill();
    c.fillStyle = 'rgba(233,237,239,0.8)';
    c.fillRect(x + 6, 36 + i * 25, w - 26, 3);
    c.fillRect(x + 6, 42 + i * 25, (w - 26) * 0.6, 2);
  }
  c.fillStyle = '#1a2329';
  c.fillRect(194, 254, 318, 18);
  c.fillStyle = '#2a3942';
  c.fillRect(214, 258, 270, 10);
  barraTareas(c);
}
function pantallaTodo(c) {
  c.fillStyle = '#1f2823';
  c.fillRect(0, 0, 512, 288);
  c.fillStyle = '#27332c';
  c.fillRect(0, 0, 86, 272);
  c.fillStyle = '#9fd08a';
  c.beginPath();
  c.arc(14, 14, 6, 0, Math.PI * 2);
  c.fill();
  c.fillStyle = '#e9e3d2';
  c.font = '700 9px serif';
  c.fillText('Todo', 26, 17);
  for (let i = 0; i < 11; i++) {
    if (i === 6) {
      c.fillStyle = '#9fd08a';
      c.beginPath();
      c.roundRect(6, 33 + i * 19, 74, 14, 5);
      c.fill();
    }
    c.fillStyle = i === 6 ? '#1f2823' : '#a9b5ab';
    c.fillRect(12, 38 + i * 19, 5, 5);
    c.fillRect(22, 39 + i * 19, 30 + (i * 13) % 22, 3);
  }
  c.fillStyle = '#e9e3d2';
  c.font = '700 15px serif';
  c.fillText('Hogar', 98, 24);
  c.fillStyle = '#a9b5ab';
  ['Inventario', 'Compras', 'Gemelo 3D', 'Códigos QR'].forEach((texto, i) => {
    c.font = `${i === 2 ? 700 : 400} 6px sans-serif`;
    c.fillText(texto, 98 + i * 40, 38);
  });
  // La maqueta del piso dentro de su tarjeta.
  const fondo = c.createLinearGradient(98, 46, 400, 250);
  fondo.addColorStop(0, '#d9ccb6');
  fondo.addColorStop(1, '#b8a78c');
  c.fillStyle = fondo;
  c.beginPath();
  c.roundRect(98, 46, 310, 214, 8);
  c.fill();
  const tonos = ['#c24a70', '#cfdcc0', '#d6c3a8', '#c4bfd6', '#a9cdbf', '#b4bfae', '#ece8de', '#e6dabf', '#dccdb2'];
  for (let i = 0; i < 12; i++) {
    c.save();
    c.translate(250 + ((i % 4) - Math.floor(i / 4)) * 34, 96 + ((i % 4) + Math.floor(i / 4)) * 19);
    c.fillStyle = '#efe9dc';
    c.beginPath();
    c.moveTo(0, -22);
    c.lineTo(34, -3);
    c.lineTo(0, 16);
    c.lineTo(-34, -3);
    c.fill();
    c.fillStyle = tonos[i % tonos.length];
    c.beginPath();
    c.moveTo(0, -19);
    c.lineTo(30, -3);
    c.lineTo(0, 13);
    c.lineTo(-30, -3);
    c.fill();
    c.fillStyle = ['#b4533a', '#6b3620', '#3b3537', '#f1f0ec'][i % 4];
    c.fillRect(-8, -9, 12, 7);
    c.restore();
  }
  for (let i = 0; i < 9; i++) {
    c.fillStyle = i === 0 ? '#f3ece0' : 'rgba(36,32,29,0.78)';
    c.beginPath();
    c.roundRect(104 + i * 32, 51, 29, 9, 4);
    c.fill();
  }
  c.fillStyle = '#27332c';
  c.beginPath();
  c.roundRect(418, 84, 84, 96, 8);
  c.fill();
  c.fillStyle = '#e9e3d2';
  c.font = '700 7px sans-serif';
  c.fillText('Habitaciones (5)', 426, 98);
  for (let i = 0; i < 5; i++) {
    c.fillStyle = '#a9b5ab';
    c.fillRect(426, 108 + i * 13, 36, 3);
    c.fillStyle = '#9fd08a';
    c.beginPath();
    c.arc(486, 110 + i * 13, 4, 0, Math.PI * 2);
    c.fill();
  }
  barraTareas(c);
}

// ---------- Ventiladores RGB de la torre ----------
let aspas = null;
function texturaAspas() {
  if (aspas) return aspas;
  const [lienzo, c] = lienzo2(256, 256);
  c.clearRect(0, 0, 256, 256);
  const arco = c.createConicGradient(0, 128, 128);
  ['#ff3bd4', '#7a5cff', '#2fc6ff', '#3bff9a', '#f5ff4a', '#ff8a3c', '#ff3bd4'].forEach((color, i) => arco.addColorStop(i / 6, color));
  c.fillStyle = arco;
  for (let i = 0; i < 9; i++) {
    c.save();
    c.translate(128, 128);
    c.rotate(i * Math.PI * 2 / 9);
    c.beginPath();
    c.moveTo(22, -4);
    c.bezierCurveTo(60, -46, 100, -40, 112, -6);
    c.bezierCurveTo(90, 4, 56, 12, 24, 14);
    c.fill();
    c.restore();
  }
  c.fillStyle = 'rgba(255,255,255,0.35)';
  c.beginPath();
  c.arc(128, 128, 116, 0, Math.PI * 2);
  c.arc(128, 128, 30, 0, Math.PI * 2, true);
  c.fill('evenodd');
  c.fillStyle = '#f2f2f5';
  c.beginPath();
  c.arc(128, 128, 28, 0, Math.PI * 2);
  c.fill();
  c.fillStyle = '#c9c9d2';
  c.beginPath();
  c.arc(128, 128, 14, 0, Math.PI * 2);
  c.fill();
  aspas = pintada(lienzo);
  return aspas;
}
// Ventilador de 120 mm: marco blanco con el hueco redondo, aro de luz, aspas translúcidas y buje. Mira hacia +z.
function ventilador(padre, x, y, z, giroY, giroX = 0) {
  const grupo = new THREE.Group();
  const lado = 0.12;
  const marco = new THREE.Shape();
  marco.moveTo(-lado / 2, -lado / 2);
  marco.lineTo(lado / 2, -lado / 2);
  marco.lineTo(lado / 2, lado / 2);
  marco.lineTo(-lado / 2, lado / 2);
  marco.lineTo(-lado / 2, -lado / 2);
  const hueco = new THREE.Path();
  hueco.absarc(0, 0, 0.056, 0, Math.PI * 2, true);
  marco.holes.push(hueco);
  const cuerpo = new THREE.Mesh(new THREE.ExtrudeGeometry(marco, { depth: 0.024, bevelEnabled: false, curveSegments: 28 }), material('#f1f1f4', { roughness: 0.5 }));
  cuerpo.position.z = -0.012;
  grupo.add(cuerpo);
  for (const zz of [-0.0125, 0.0125]) {
    const aro = new THREE.Mesh(new THREE.TorusGeometry(0.0555, 0.0022, 8, 48), luzPropia('#ff7ae6'));
    aro.position.z = zz;
    grupo.add(aro);
  }
  const disco = new THREE.Mesh(new THREE.CircleGeometry(0.054, 40),
    new THREE.MeshBasicMaterial({ map: texturaAspas(), transparent: true, side: THREE.DoubleSide }));
  disco.position.z = 0.002;
  grupo.add(disco);
  for (const [dx, dy] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) rosca(grupo, material('#9a9aa2', { metalness: 0.7, roughness: 0.4 }), 0.003, 0.026, dx * 0.0525, dy * 0.0525, 0, 'z', 8);
  grupo.position.set(x, y, z);
  grupo.rotation.set(giroX, giroY, 0);
  padre.add(grupo);
}

const ESCRITORIO = {
  tablero_corcho: {
    nombre: 'Tablero de corcho', ancho: 0.9, fondo: 0.03, alto: 0.6, apoyado: true,
    construir(grupo) {
      const marco = '#b06a3c';
      pieza(grupo, marco, 0.9, 0.022, 0.022, 0, 0, 0);
      pieza(grupo, marco, 0.9, 0.022, 0.022, 0, 0.578, 0);
      for (const x of [-0.439, 0.439]) pieza(grupo, marco, 0.022, 0.6, 0.022, x, 0, 0);
      const corcho = new THREE.Mesh(new THREE.PlaneGeometry(0.86, 0.56), new THREE.MeshStandardMaterial({ map: texturaCorcho(), roughness: 0.95 }));
      corcho.position.set(0, 0.3, 0.004);
      grupo.add(corcho);
      pieza(grupo, '#8a6a44', 0.86, 0.56, 0.006, 0, 0.02, -0.006);
      // Chinchetas de colores sujetando los papeles.
      const chinchetas = [[0.2, 0.52, '#d23a3a'], [0.33, 0.32, '#e9c23c'], [0.06, 0.34, '#3a7fd2'], [-0.3, 0.36, '#3aa860'], [-0.34, 0.5, '#d23a3a'], [0.4, 0.4, '#f1f1f1'], [-0.4, 0.26, '#e9c23c']];
      for (const [x, y, color] of chinchetas) {
        rosca(grupo, material(color, { roughness: 0.3 }), 0.006, 0.004, x, y, 0.008, 'z', 14);
        rosca(grupo, material(color, { roughness: 0.3 }), 0.0035, 0.006, x, y, 0.012, 'z', 12);
      }
    },
  },
  monitor_principal: {
    nombre: 'Pantalla principal', ancho: 0.62, fondo: 0.24, alto: 0.5, sobremesa: true,
    construir(grupo) {
      const negro = plasticoNegro();
      const base = 0.105;
      // Panel fino con marco casi sin borde y barbilla abajo.
      rb(grupo, negro, 0.614, 0.362, 0.012, 0, base, 0, 0.004);
      pantalla(grupo, pantallaTodo, 0.604, 0.34, 0, base + 0.188, 0.0062);
      rb(grupo, material('#1b1b1e', { roughness: 0.35 }), 0.614, 0.014, 0.013, 0, base, 0.0005, 0.003);
      const piloto = new THREE.Mesh(cubo, luzPropia('#e9f3ff'));
      piloto.scale.set(0.006, 0.0015, 0.001);
      piloto.position.set(0.28, base + 0.006, 0.0072);
      grupo.add(piloto);
      // Trasera: joroba de la electrónica con rejilla y puertos.
      rb(grupo, negro, 0.36, 0.2, 0.03, 0, base + 0.07, -0.02, 0.012);
      for (let i = 0; i < 9; i++) rb(grupo, material('#050506'), 0.2, 0.002, 0.002, 0, base + 0.2 + i * 0.006, -0.0352, 0.0005, 1);
      for (const x of [-0.06, -0.03, 0, 0.03]) rb(grupo, material('#3a3d44', { metalness: 0.6, roughness: 0.4 }), 0.016, 0.006, 0.004, x, base + 0.078, -0.036, 0.001, 1);
      // Brazo con bisagra y pie en V de varilla.
      rosca(grupo, aluminio(), 0.014, 0.05, 0, base + 0.15, -0.04, 'x');
      rb(grupo, negro, 0.036, 0.16, 0.014, 0, 0.012, -0.05, 0.005).rotation.x = 0.12;
      for (const l of [-1, 1]) {
        cable(grupo, [[0, 0.016, -0.055], [l * 0.05, 0.008, -0.03], [l * 0.19, 0.005, 0.09]], 0.006, negro);
        rosca(grupo, material('#0a0a0b', { roughness: 0.9 }), 0.007, 0.003, l * 0.19, 0.0015, 0.09);
      }
      cable(grupo, [[0.03, base + 0.08, -0.04], [0.04, 0.05, -0.08], [0.1, 0.004, -0.1]], 0.0028, material('#0c0c0d', { roughness: 0.7 }));
      // Cámara web con pinza, lente y piloto.
      const camara = new THREE.Group();
      rb(camara, material('#18181b', { roughness: 0.45 }), 0.094, 0.03, 0.03, 0, 0.004, 0, 0.013, 6);
      rb(camara, material('#101012'), 0.05, 0.006, 0.04, 0, -0.002, -0.008, 0.002);
      rosca(camara, material('#0a0a0c', { roughness: 0.15, metalness: 0.4 }), 0.0095, 0.004, 0, 0.019, 0.0155, 'z');
      rosca(camara, material('#27314a', { roughness: 0.05, metalness: 0.6 }), 0.0055, 0.0045, 0, 0.019, 0.0158, 'z');
      const aroLente = new THREE.Mesh(new THREE.TorusGeometry(0.0095, 0.0009, 6, 24), material('#5a5d66', { metalness: 0.8, roughness: 0.3 }));
      aroLente.position.set(0, 0.019, 0.0176);
      camara.add(aroLente);
      const led = new THREE.Mesh(new THREE.CircleGeometry(0.0012, 10), luzPropia('#7fd6ff'));
      led.position.set(0.024, 0.019, 0.0152);
      camara.add(led);
      camara.position.set(0, base + 0.362, 0.002);
      grupo.add(camara);
    },
  },
  monitor_asus: {
    nombre: 'Pantalla ASUS', ancho: 0.57, fondo: 0.25, alto: 0.47, sobremesa: true,
    construir(grupo) {
      const negro = material('#0f0f11', { roughness: 0.3 });
      const base = 0.115;
      // Carcasa gruesa de marco ancho, con su fila de botones y el piloto.
      rb(grupo, negro, 0.57, 0.345, 0.03, 0, base, 0, 0.01);
      rb(grupo, plasticoNegro(), 0.48, 0.26, 0.03, 0, base + 0.045, -0.022, 0.02);
      pantalla(grupo, pantallaChat, 0.526, 0.296, 0, base + 0.18, 0.0153);
      for (let i = 0; i < 6; i++) rb(grupo, material('#2a2a2e'), 0.006, 0.002, 0.002, 0.15 + i * 0.016, base + 0.012, 0.0152, 0.0008, 1);
      const piloto = new THREE.Mesh(new THREE.CircleGeometry(0.0018, 10), luzPropia('#ffb347'));
      piloto.position.set(0.262, base + 0.013, 0.0156);
      grupo.add(piloto);
      const [rotulo, c] = lienzo2(128, 32);
      c.fillStyle = '#b9bcc4';
      c.font = '700 26px sans-serif';
      c.textAlign = 'center';
      c.fillText('ASUS', 64, 25);
      const marca = new THREE.Mesh(new THREE.PlaneGeometry(0.04, 0.01), new THREE.MeshBasicMaterial({ map: pintada(rotulo), transparent: true }));
      marca.position.set(0, base + 0.013, 0.0154);
      grupo.add(marca);
      for (let i = 0; i < 12; i++) rb(grupo, material('#050506'), 0.3, 0.002, 0.002, 0, base + 0.22 + i * 0.006, -0.0372, 0.0005, 1);
      // Columna con el aro pasacables y base redonda con su anillo rojo.
      rb(grupo, plasticoNegro(), 0.07, 0.2, 0.035, 0, 0.012, -0.05, 0.012);
      const pasacables = new THREE.Mesh(new THREE.TorusGeometry(0.018, 0.005, 8, 20), plasticoNegro());
      pasacables.position.set(0, 0.07, -0.072);
      grupo.add(pasacables);
      rosca(grupo, negro, 0.122, 0.012, 0, 0.006, -0.03, 'y', 48);
      rosca(grupo, material('#17171a', { roughness: 0.25 }), 0.075, 0.004, 0, 0.014, -0.03, 'y', 40);
      const anillo = new THREE.Mesh(new THREE.TorusGeometry(0.076, 0.0022, 8, 48), material('#a3121c', { roughness: 0.3, metalness: 0.4 }));
      anillo.rotation.x = Math.PI / 2;
      anillo.position.set(0, 0.0135, -0.03);
      grupo.add(anillo);
      cable(grupo, [[0, base + 0.06, -0.035], [0.01, 0.08, -0.075], [0.03, 0.02, -0.1], [0.1, 0.004, -0.11]], 0.003, material('#0c0c0d', { roughness: 0.7 }));
    },
  },
  teclado: {
    nombre: 'Teclado', ancho: 0.44, fondo: 0.17, alto: 0.045, sobremesa: true,
    construir(grupo) {
      const u = 0.019;
      // Distribución española completa: cada fila es una lista de [ancho en teclas, rótulo]; un número solo es un hueco.
      const filas = [
        [[1, 'Esc'], 1, [1, 'F1'], [1, 'F2'], [1, 'F3'], [1, 'F4'], 0.5, [1, 'F5'], [1, 'F6'], [1, 'F7'], [1, 'F8'], 0.5, [1, 'F9'], [1, 'F10'], [1, 'F11'], [1, 'F12'],
          0.25, [1, 'Imp'], [1, 'Bloq'], [1, 'Pau']],
        [...'º1234567890\'¡'].map((t) => [1, t]).concat([[2, '⟵'], 0.25, [1, 'Ins'], [1, 'Ini'], [1, 'Re'], 0.25, [1, 'Num'], [1, '/'], [1, '*'], [1, '-']]),
        [[1.5, 'Tab'], ...[...'QWERTYUIOP`+'].map((t) => [1, t]), [1.5, '↵'], 0.25, [1, 'Supr'], [1, 'Fin'], [1, 'Av'], 0.25, [1, '7'], [1, '8'], [1, '9'], [1, '+', 2]],
        [[1.75, 'Mayús'], ...[...'ASDFGHJKLÑ´Ç'].map((t) => [1, t]), [1.25, ''], 3.5, [1, '4'], [1, '5'], [1, '6']],
        [[1.25, '⇧'], [1, '<'], ...[...'ZXCVBNM,.-'].map((t) => [1, t]), [2.75, '⇧'], 1.25, [1, '↑'], 1.25, [1, '1'], [1, '2'], [1, '3'], [1, '↵', 2]],
        [[1.25, 'Ctrl'], [1.25, '❖'], [1.25, 'Alt'], [6.25, ''], [1.25, 'AltGr'], [1.25, 'Fn'], [1.25, '☰'], [1.25, 'Ctrl'], 0.25, [1, '←'], [1, '↓'], [1, '→'], 0.25, [2, '0'], [1, '.']],
      ];
      const rojas = new Set(['W', 'A', 'S', 'D']);
      const teclas = [];
      filas.forEach((fila, f) => {
        let x = 0;
        for (const tecla of fila) {
          if (typeof tecla === 'number') {
            x += tecla;
            continue;
          }
          const [ancho, rotulo, alto = 1] = tecla;
          teclas.push({ x: x + ancho / 2, z: f + (f ? 0.5 : 0) + alto / 2, ancho, alto, rotulo });
          x += ancho;
        }
      });
      const anchoTotal = 22.5;
      const fondoTotal = 6.5;
      const cuerpo = new THREE.Group();
      // Placa de aluminio cepillado con el borde biselado y la franja superior.
      rb(cuerpo, plasticoNegro(), 0.438, 0.012, 0.166, 0, 0, 0, 0.004);
      rb(cuerpo, aluminio(), 0.44, 0.004, 0.168, 0, 0.012, 0, 0.0015, 2);
      // Resplandor rosa que se cuela entre las teclas: un halo difuminado bajo cada una.
      const [halo, ch] = lienzo2(anchoTotal * 40, fondoTotal * 40);
      ch.fillStyle = '#0a0a0c';
      ch.fillRect(0, 0, halo.width, halo.height);
      ch.shadowColor = '#ff4fd8';
      ch.shadowBlur = 9;
      ch.fillStyle = '#ff7ae6';
      for (const t of teclas) ch.fillRect((t.x - t.ancho / 2) * 40 + 3, (t.z - t.alto / 2) * 40 + 3, t.ancho * 40 - 6, t.alto * 40 - 6);
      const resplandor = new THREE.Mesh(new THREE.PlaneGeometry(anchoTotal * u, fondoTotal * u), new THREE.MeshBasicMaterial({ map: pintada(halo) }));
      resplandor.rotation.x = -Math.PI / 2;
      resplandor.position.set(0, 0.0163, 0.016);
      cuerpo.add(resplandor);
      // Capuchones: tronco de pirámide, una sola pieza repetida por cada tecla.
      const capuchon = new THREE.BoxGeometry(1, 1, 1);
      const p = capuchon.attributes.position;
      for (let i = 0; i < p.count; i++) if (p.getY(i) > 0) p.setXYZ(i, p.getX(i) * 0.78, p.getY(i), p.getZ(i) * 0.78 - 0.03);
      capuchon.translate(0, 0.5, 0);
      capuchon.computeVertexNormals();
      const tanda = (lista, color) => {
        const malla = new THREE.InstancedMesh(capuchon, material(color, { roughness: 0.55 }), lista.length);
        const m = new THREE.Matrix4();
        lista.forEach((t, i) => {
          m.makeScale(t.ancho * u - 0.0014, 0.0085, t.alto * u - 0.0014);
          m.setPosition((t.x - anchoTotal / 2) * u, 0.0195, (t.z - fondoTotal / 2) * u + 0.016);
          malla.setMatrixAt(i, m);
        });
        malla.castShadow = true;
        cuerpo.add(malla);
      };
      tanda(teclas.filter((t) => !rojas.has(t.rotulo)), '#17171a');
      tanda(teclas.filter((t) => rojas.has(t.rotulo)), '#c9242c');
      // Rótulos retroiluminados: una lámina transparente con todas las letras, justo sobre los capuchones.
      const px = 72;
      const [lienzo, c] = lienzo2(anchoTotal * px, fondoTotal * px);
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.shadowColor = '#ff5ad8';
      c.shadowBlur = 6;
      for (const t of teclas) {
        c.fillStyle = rojas.has(t.rotulo) ? '#ffffff' : '#ffb1ef';
        c.font = `700 ${t.rotulo.length > 2 ? 15 : t.rotulo.length > 1 ? 19 : 26}px sans-serif`;
        c.fillText(t.rotulo, t.x * px, (t.z - 0.03) * px - (t.alto > 1 ? 0 : 3));
      }
      const letras = new THREE.Mesh(new THREE.PlaneGeometry(anchoTotal * u, fondoTotal * u),
        new THREE.MeshBasicMaterial({ map: pintada(lienzo), transparent: true, depthWrite: false }));
      letras.rotation.x = -Math.PI / 2;
      letras.position.set(0, 0.0282, 0.016 - 0.03 * 0.0085);
      cuerpo.add(letras);
      // Franja de arriba: rueda de volumen, botones multimedia, pilotos y el emblema.
      rosca(cuerpo, material('#8d9096', { metalness: 0.85, roughness: 0.3 }), 0.006, 0.03, 0.185, 0.0185, -0.068, 'x', 20);
      for (let i = 0; i < 12; i++) rb(cuerpo, material('#5a5d63', { metalness: 0.8, roughness: 0.4 }), 0.0006, 0.0125, 0.0125, 0.172 + i * 0.0024, 0.01225, -0.068, 0.0002, 1);
      for (let i = 0; i < 4; i++) rb(cuerpo, material('#1d1d20', { roughness: 0.4 }), 0.013, 0.003, 0.007, 0.105 + i * 0.016, 0.016, -0.07, 0.001, 2);
      for (let i = 0; i < 3; i++) {
        const piloto = new THREE.Mesh(new THREE.CircleGeometry(0.0013, 8), luzPropia(i ? '#3a1630' : '#ff7ae6'));
        piloto.rotation.x = -Math.PI / 2;
        piloto.position.set(-0.19 + i * 0.008, 0.0162, -0.07);
        cuerpo.add(piloto);
      }
      rb(cuerpo, material('#b9bcc4', { metalness: 0.8, roughness: 0.3 }), 0.02, 0.0008, 0.006, 0, 0.016, -0.07, 0.0003, 1);
      // Patas traseras desplegadas, tacos de goma y el cable trenzado.
      for (const x of [-0.19, 0.19]) {
        rb(cuerpo, plasticoNegro(), 0.03, 0.012, 0.012, x, -0.011, -0.07, 0.003);
        rb(cuerpo, material('#0a0a0b', { roughness: 0.95 }), 0.03, 0.002, 0.01, x, -0.002, 0.072, 0.001, 1);
      }
      cuerpo.rotation.x = 0.075;
      cuerpo.position.y = 0.008;
      grupo.add(cuerpo);
      cable(grupo, [[0.02, 0.02, -0.085], [0.025, 0.012, -0.12], [0.0, 0.004, -0.17], [-0.05, 0.003, -0.22]], 0.003, material('#151517', { roughness: 0.8 }));
    },
  },
  raton: {
    nombre: 'Ratón', ancho: 0.07, fondo: 0.125, alto: 0.045, sobremesa: true,
    construir(grupo) {
      // Carcasa: una esfera deformada con la joroba atrás, el morro estrecho y la base plana.
      const anchoEn = (t) => 0.026 + 0.008 * Math.sin(Math.PI * Math.pow(t, 1.15));
      const altoEn = (t) => 0.011 + 0.03 * Math.sin(Math.PI * Math.pow(t, 1.45));
      const carcasa = new THREE.SphereGeometry(1, 56, 36);
      const p = carcasa.attributes.position;
      for (let i = 0; i < p.count; i++) {
        const t = (p.getZ(i) + 1) / 2;
        const y = p.getY(i);
        p.setXYZ(i, p.getX(i) * anchoEn(t) * (y > 0 ? 1 : 0.94), y > 0 ? y * altoEn(t) : y * 0.004, p.getZ(i) * 0.062);
      }
      carcasa.computeVertexNormals();
      const cuerpo = new THREE.Mesh(carcasa, material('#161618', { roughness: 0.6 }));
      cuerpo.position.y = 0.004;
      cuerpo.castShadow = true;
      grupo.add(cuerpo);
      const lomo = (t, dx = 0) => [dx, 0.004 + altoEn(t) * Math.sqrt(Math.max(0, 1 - (dx / anchoEn(t)) ** 2)) + 0.0003, (t * 2 - 1) * 0.062 * Math.sqrt(1 - 0)];
      const negro = material('#050506', { roughness: 0.4 });
      // Ranuras que separan los dos botones y el corte con la joroba.
      cable(grupo, [0.06, 0.14, 0.24, 0.34, 0.44].map((t) => lomo(t)), 0.0006, negro);
      cable(grupo, [-0.024, -0.012, 0, 0.012, 0.024].map((dx) => lomo(0.46, dx)), 0.0005, negro);
      // Rueda de goma estriada con sus aros de luz y el botón de sensibilidad.
      const [, yRueda, zRueda] = lomo(0.2);
      rosca(grupo, material('#0c0c0d', { roughness: 0.9 }), 0.0095, 0.0075, 0, yRueda - 0.003, zRueda, 'x', 28);
      for (let i = 0; i < 14; i++) {
        const diente = rb(grupo, material('#1c1c1f', { roughness: 0.9 }), 0.0075, 0.0012, 0.0012, 0, yRueda - 0.0036, zRueda, 0.0003, 1);
        const a = i * Math.PI * 2 / 14;
        diente.position.set(0, yRueda - 0.003 + Math.sin(a) * 0.0095, zRueda + Math.cos(a) * 0.0095);
      }
      for (const x of [-0.0042, 0.0042]) {
        const aro = new THREE.Mesh(new THREE.TorusGeometry(0.0086, 0.0006, 6, 24), luzPropia('#b6ff3a'));
        aro.rotation.y = Math.PI / 2;
        aro.position.set(x, yRueda - 0.003, zRueda);
        grupo.add(aro);
      }
      const [, yBoton, zBoton] = lomo(0.36);
      rb(grupo, material('#232326', { roughness: 0.4 }), 0.006, 0.002, 0.009, 0, yBoton - 0.0012, zBoton, 0.001, 2);
      // Botones laterales del pulgar y agarre de goma.
      for (const z of [-0.012, 0.004]) rb(grupo, material('#232326', { roughness: 0.35 }), 0.003, 0.006, 0.014, -anchoEn(0.45) + 0.0006, 0.019, z, 0.0012, 2);
      for (const l of [-1, 1]) {
        const goma = rb(grupo, material('#0d0d0e', { roughness: 0.95 }), 0.002, 0.012, 0.05, l * (anchoEn(0.6) - 0.0012), 0.005, 0.012, 0.001, 2);
        goma.rotation.y = l * -0.08;
      }
      // Logotipo iluminado en la joroba.
      const [lienzo, c] = lienzo2(96, 96);
      c.strokeStyle = '#c8ff3a';
      c.lineWidth = 7;
      c.lineCap = 'round';
      c.shadowColor = '#c8ff3a';
      c.shadowBlur = 8;
      for (let i = 0; i < 3; i++) {
        c.save();
        c.translate(48, 48);
        c.rotate(i * Math.PI * 2 / 3);
        c.beginPath();
        c.moveTo(0, -6);
        c.bezierCurveTo(16, -18, 26, -30, 10, -38);
        c.bezierCurveTo(2, -40, -6, -32, 2, -26);
        c.stroke();
        c.restore();
      }
      const logo = new THREE.Mesh(new THREE.PlaneGeometry(0.02, 0.02), new THREE.MeshBasicMaterial({ map: pintada(lienzo), transparent: true, depthWrite: false }));
      const [, yLogo, zLogo] = lomo(0.8);
      logo.rotation.x = -Math.PI / 2 + 0.62;
      logo.position.set(0, yLogo + 0.0006, zLogo);
      grupo.add(logo);
      // Franja de luz en la base y cable trenzado por delante.
      const franja = new THREE.Mesh(new THREE.TorusGeometry(1, 0.02, 6, 48), luzPropia('#9bff3a'));
      franja.rotation.x = Math.PI / 2;
      franja.scale.set(0.0325, 0.059, 0.03);
      franja.position.set(0, 0.0032, 0.003);
      grupo.add(franja);
      cable(grupo, [[0, 0.012, -0.06], [0.004, 0.008, -0.085], [0.02, 0.004, -0.12], [0.012, 0.003, -0.17]], 0.0018, material('#151517', { roughness: 0.8 }));
    },
  },
  alfombrilla: {
    nombre: 'Alfombrilla', ancho: 0.8, fondo: 0.36, alto: 0.004, sobremesa: true,
    construir(grupo) {
      const [lienzo, c] = lienzo2(1024, 460);
      const fondo = c.createLinearGradient(0, 0, 1024, 460);
      fondo.addColorStop(0, '#3a3b40');
      fondo.addColorStop(1, '#232428');
      c.fillStyle = fondo;
      c.fillRect(0, 0, 1024, 460);
      let semilla = 17;
      const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
      // Piedra desgastada con salpicaduras rojas.
      for (let i = 0; i < 420; i++) {
        const gris = 60 + azar() * 70;
        c.fillStyle = `rgba(${gris},${gris},${gris + 6},${0.08 + azar() * 0.2})`;
        c.beginPath();
        c.ellipse(azar() * 1024, azar() * 460, 6 + azar() * 60, 4 + azar() * 26, azar() * 3, 0, Math.PI * 2);
        c.fill();
      }
      for (let i = 0; i < 46; i++) {
        const x = azar() < 0.6 ? 120 + azar() * 260 : azar() * 1024;
        const y = azar() < 0.6 ? 250 + azar() * 190 : azar() * 460;
        c.fillStyle = `rgba(${150 + azar() * 60},${20 + azar() * 20},${24 + azar() * 16},${0.45 + azar() * 0.4})`;
        c.beginPath();
        c.ellipse(x, y, 4 + azar() * 46, 3 + azar() * 20, azar() * 3, 0, Math.PI * 2);
        c.fill();
      }
      c.fillStyle = '#c9ccd2';
      c.font = '700 34px serif';
      c.textAlign = 'center';
      c.fillText('WARHAMMER', 512, 46);
      c.font = '600 13px sans-serif';
      c.fillText('40,000', 512, 64);
      c.strokeStyle = '#111113';
      c.lineWidth = 6;
      c.setLineDash([5, 3]);
      c.strokeRect(3, 3, 1018, 454);
      const tela = new THREE.MeshStandardMaterial({ map: pintada(lienzo), roughness: 0.95 });
      const goma = material('#101012', { roughness: 0.95 });
      const malla = new THREE.Mesh(new RoundedBoxGeometry(0.8, 0.004, 0.36, 2, 0.0018), [goma, goma, tela, goma, goma, goma]);
      malla.position.y = 0.002;
      malla.receiveShadow = true;
      grupo.add(malla);
    },
  },
  torre_pc: {
    nombre: 'Torre del PC', ancho: 0.24, fondo: 0.45, alto: 0.48, sobremesa: true,
    construir(grupo) {
      const blanco = material('#f1f1f4', { roughness: 0.45 });
      const cristal = new THREE.MeshPhysicalMaterial({ color: '#dff0f8', transparent: true, opacity: 0.14, roughness: 0.03, clearcoat: 1 });
      const neon = (ancho, alto, fondo, x, y, z, color = '#ff4fd8') => {
        const malla = new THREE.Mesh(cubo, luzPropia(color));
        malla.scale.set(ancho, alto, fondo);
        malla.position.set(x, y + alto / 2, z);
        grupo.add(malla);
      };
      const hoja = (ancho, alto, fondo, x, y, z) => {
        const malla = new THREE.Mesh(cubo, cristal);
        malla.scale.set(ancho, alto, fondo);
        malla.position.set(x, y + alto / 2, z);
        grupo.add(malla);
      };
      // Chapa perforada para el techo y el lateral de la pared.
      const [rejilla, c] = lienzo2(256, 256);
      c.fillStyle = '#f1f1f4';
      c.fillRect(0, 0, 256, 256);
      c.fillStyle = '#b9bac2';
      for (let i = 0; i < 26; i++) for (let j = 0; j < 26; j++) {
        c.beginPath();
        c.arc(8 + i * 9.6 + (j % 2) * 4.8, 8 + j * 9.6, 2.6, 0, Math.PI * 2);
        c.fill();
      }
      const perforado = new THREE.MeshStandardMaterial({ map: pintada(rejilla), roughness: 0.5 });
      // Chasis: patas, base con zócalo, techo, trasera y lateral ciego.
      for (const z of [-0.17, 0.17]) rb(grupo, blanco, 0.2, 0.018, 0.04, 0, 0, z, 0.006);
      rb(grupo, blanco, 0.24, 0.032, 0.45, 0, 0.018, 0, 0.006);
      rb(grupo, blanco, 0.24, 0.018, 0.45, 0, 0.462, 0, 0.006);
      rb(grupo, blanco, 0.24, 0.412, 0.016, 0, 0.05, -0.217, 0.003);
      rb(grupo, blanco, 0.016, 0.412, 0.45, 0.112, 0.05, 0, 0.003);
      const techo = new THREE.Mesh(new THREE.PlaneGeometry(0.2, 0.36), perforado);
      techo.rotation.x = -Math.PI / 2;
      techo.position.set(0, 0.4805, -0.01);
      grupo.add(techo);
      // Cristal delante y en el lateral de las pantallas, sin pilar en la esquina.
      hoja(0.222, 0.412, 0.005, -0.008, 0.05, 0.2225);
      hoja(0.005, 0.412, 0.44, -0.1175, 0.05, 0.003);
      // Botonera y puertos en el frontal de la base.
      const boton = rosca(grupo, material('#d5d6dc', { metalness: 0.7, roughness: 0.3 }), 0.006, 0.003, 0.08, 0.034, 0.2255, 'z');
      const aroBoton = new THREE.Mesh(new THREE.TorusGeometry(0.006, 0.0008, 6, 20), luzPropia('#ffffff'));
      aroBoton.position.copy(boton.position);
      aroBoton.position.z += 0.0016;
      grupo.add(aroBoton);
      for (const x of [0.02, 0.04]) rb(grupo, material('#2a61c8'), 0.012, 0.005, 0.002, x, 0.0315, 0.2248, 0.0005, 1);
      rb(grupo, material('#111113'), 0.008, 0.003, 0.002, 0.002, 0.0325, 0.2248, 0.001, 1);
      rosca(grupo, material('#111113'), 0.0022, 0.002, -0.015, 0.034, 0.2252, 'z', 10);
      // Cámara principal: placa base con disipadores, memorias iluminadas, bomba y tubos de la líquida.
      const placa = material('#1b1c22', { roughness: 0.6 });
      rb(grupo, placa, 0.004, 0.3, 0.25, 0.1, 0.13, -0.07, 0.001, 1);
      rb(grupo, material('#2c2e36', { metalness: 0.6, roughness: 0.4 }), 0.022, 0.09, 0.03, 0.088, 0.31, -0.165, 0.003);
      rb(grupo, material('#2c2e36', { metalness: 0.6, roughness: 0.4 }), 0.022, 0.03, 0.1, 0.088, 0.4, -0.1, 0.003);
      rb(grupo, material('#2c2e36', { metalness: 0.6, roughness: 0.4 }), 0.016, 0.05, 0.07, 0.09, 0.15, -0.02, 0.003);
      for (let i = 0; i < 4; i++) {
        rb(grupo, material('#17181d', { roughness: 0.5 }), 0.036, 0.11, 0.005, 0.08, 0.285, -0.02 + i * 0.011, 0.001, 1);
        neon(0.036, 0.006, 0.005, 0.08, 0.395, -0.02 + i * 0.011, ['#ff4fd8', '#b06aff', '#5ab8ff', '#4affc0'][i]);
      }
      rosca(grupo, material('#17181d', { roughness: 0.4 }), 0.034, 0.034, 0.08, 0.335, -0.09, 'x', 32);
      const visor = new THREE.Mesh(new THREE.CircleGeometry(0.027, 32), luzPropia('#0e0f14'));
      visor.rotation.y = -Math.PI / 2;
      visor.position.set(0.0625, 0.335, -0.09);
      grupo.add(visor);
      const anillo = new THREE.Mesh(new THREE.TorusGeometry(0.029, 0.003, 8, 36), luzPropia('#8fd6ff'));
      anillo.rotation.y = Math.PI / 2;
      anillo.position.set(0.063, 0.335, -0.09);
      grupo.add(anillo);
      const tubo = material('#101013', { roughness: 0.7 });
      cable(grupo, [[0.07, 0.345, -0.062], [0.03, 0.41, -0.03], [-0.02, 0.44, -0.02], [-0.03, 0.452, -0.06]], 0.006, tubo);
      cable(grupo, [[0.07, 0.325, -0.06], [0.02, 0.4, -0.01], [-0.04, 0.435, 0.0], [-0.06, 0.452, -0.04]], 0.006, tubo);
      // Radiador en el techo con tres ventiladores debajo.
      rb(grupo, material('#15161a', { roughness: 0.6 }), 0.12, 0.026, 0.37, -0.03, 0.436, -0.01, 0.003);
      for (const z of [-0.13, -0.01, 0.11]) ventilador(grupo, -0.03, 0.422, z, 0, Math.PI / 2);
      // Gráfica en horizontal: carcasa, sus dos ventiladores por debajo, la placa trasera y el rótulo iluminado.
      rb(grupo, material('#1d1e24', { roughness: 0.45 }), 0.11, 0.042, 0.27, 0.04, 0.2, -0.06, 0.006);
      rb(grupo, material('#33353e', { metalness: 0.7, roughness: 0.35 }), 0.112, 0.003, 0.272, 0.04, 0.242, -0.06, 0.001, 1);
      neon(0.002, 0.008, 0.11, -0.0155, 0.215, -0.04, '#ff4fd8');
      for (const z of [-0.12, 0.0]) {
        const aspa = new THREE.Mesh(new THREE.CircleGeometry(0.04, 28), new THREE.MeshBasicMaterial({ map: texturaAspas(), transparent: true, side: THREE.DoubleSide }));
        aspa.rotation.x = Math.PI / 2;
        aspa.position.set(0.04, 0.1992, z);
        grupo.add(aspa);
      }
      cable(grupo, [[0.03, 0.245, 0.05], [0.03, 0.28, 0.09], [0.07, 0.27, 0.12], [0.1, 0.2, 0.12]], 0.005, material('#e9e9ee', { roughness: 0.6 }));
      // Columna de tres ventiladores en el lateral y dos en el suelo.
      for (const y of [0.125, 0.25, 0.375]) ventilador(grupo, 0.088, y, 0.14, -Math.PI / 2);
      for (const z of [0.1, -0.03]) ventilador(grupo, -0.03, 0.064, z, 0, -Math.PI / 2);
      // Tiras de luz por las aristas y el reflejo rosa del interior.
      neon(0.004, 0.404, 0.004, -0.108, 0.054, 0.214);
      neon(0.21, 0.004, 0.004, -0.005, 0.052, 0.214);
      neon(0.004, 0.004, 0.43, -0.108, 0.052, 0);
      neon(0.21, 0.004, 0.004, -0.005, 0.456, 0.214);
      neon(0.004, 0.004, 0.43, -0.108, 0.456, 0);
      const luz = new THREE.PointLight(0xff5ad8, 0.45, 1.5, 1.8);
      luz.position.set(-0.02, 0.26, 0.05);
      grupo.add(luz);
      return [{ x: 0, y: 0.48, ancho: 0.24, fondo: 0.45 }];
    },
  },
  mando_ps5: {
    nombre: 'Mando de PS5 violeta', ancho: 0.16, fondo: 0.106, alto: 0.066, sobremesa: true,
    construir(grupo) {
      const modelo = new THREE.Group();
      for (const [geometria, mat] of modeloMando()) {
        const malla = new THREE.Mesh(geometria, mat);
        malla.castShadow = true;
        malla.receiveShadow = true;
        modelo.add(malla);
      }
      // El modelo viene de frente: se tumba boca arriba con las empuñaduras hacia quien juega.
      modelo.rotation.x = -Math.PI / 2;
      modelo.position.y = 0.033;
      grupo.add(modelo);
    },
  },
};

export const CATALOGO = {
  ...LIBROS,
  ...ESCRITORIO,
  modulo_placa: {
    nombre: 'Módulo de la placa', ancho: 0.6, fondo: 0.62, alto: 0.9,
    construir(grupo) {
      const superficies = moduloBajo(grupo, 0.6, '#f1f0ec');
      pieza(grupo, '#fafaf7', 0.58, 0.12, 0.018, 0, 0.72, 0.27);
      for (const x of [-0.12, -0.04, 0.04, 0.12]) cilindro(grupo, '#e4e2da', 0.018, 0.02, 0.018, x, 0.77, 0.285).rotation.x = Math.PI / 2;
      pieza(grupo, '#2a2927', 0.54, 0.56, 0.01, 0, 0.13, 0.262);
      pieza(grupo, '#111113', 0.56, 0.012, 0.5, 0, 0.9, 0, { roughness: 0.25 });
      for (const [x, z] of [[-0.14, -0.1], [0.14, -0.1], [-0.14, 0.12], [0.14, 0.12]]) cilindro(grupo, '#3a3a3c', 0.07, 0.015, 0.07, x, 0.912, z);
      return superficies;
    },
  },
  lavavajillas: {
    nombre: 'Lavavajillas', ancho: 0.45, fondo: 0.62, alto: 0.9,
    construir(grupo) {
      const superficies = moduloBajo(grupo, 0.45, '#f4f3ef');
      pieza(grupo, '#fafaf7', 0.44, 0.74, 0.018, 0, 0.11, 0.27);
      pieza(grupo, '#dddcd6', 0.4, 0.008, 0.006, 0, 0.74, 0.282);
      return superficies;
    },
  },
  modulo_fregadero: {
    nombre: 'Módulo del fregadero', ancho: 0.7, fondo: 0.62, alto: 0.9,
    construir(grupo) {
      const superficies = moduloBajo(grupo, 0.7, MENTA);
      const puerta = puertaLisa(MENTA, 0.68, 0.72, true);
      puerta.position.set(-0.34, 0.12, 0.272);
      grupo.add(puerta);
      pieza(grupo, '#b9bbbd', 0.5, 0.012, 0.4, 0, 0.9, 0.02, { metalness: 0.7, roughness: 0.3 });
      pieza(grupo, '#8f9193', 0.4, 0.004, 0.3, 0, 0.912, 0.02, { metalness: 0.7, roughness: 0.35 });
      const metal = { metalness: 0.8, roughness: 0.25 };
      pieza(grupo, '#c9c9c6', 0.03, 0.28, 0.03, 0, 0.9, -0.24, metal);
      pieza(grupo, '#c9c9c6', 0.03, 0.03, 0.18, 0, 1.16, -0.17, metal);
      return superficies;
    },
  },
  modulo_esquina: {
    nombre: 'Módulo de esquina', ancho: 0.62, fondo: 0.62, alto: 0.9,
    construir: (grupo) => moduloBajo(grupo, 0.62, MENTA),
  },
  modulo_bajo: {
    nombre: 'Módulo bajo', ancho: 0.3, fondo: 0.62, alto: 0.9,
    construir(grupo) {
      const superficies = moduloBajo(grupo, 0.3, MENTA);
      cajonFrente(grupo, MENTA, 0.28, 0.14, 0, 0.7, 0.272);
      const puerta = puertaLisa(MENTA, 0.28, 0.56, true);
      puerta.position.set(-0.14, 0.12, 0.272);
      grupo.add(puerta);
      return superficies;
    },
  },
  columna_horno: {
    nombre: 'Columna del horno', ancho: 0.55, fondo: 0.6, alto: 2.3,
    construir(grupo) {
      pieza(grupo, GRANITO, 0.55, 0.1, 0.5, 0, 0, -0.03);
      pieza(grupo, MENTA, 0.55, 2.2, 0.56, 0, 0.1, -0.02);
      cajonFrente(grupo, MENTA, 0.53, 0.24, 0, 0.12, 0.272);
      cajonFrente(grupo, MENTA, 0.53, 0.24, 0, 0.38, 0.272);
      // Horno con puerta abatible.
      pieza(grupo, '#f4f3ef', 0.54, 0.6, 0.02, 0, 0.64, 0.268);
      const horno = new THREE.Group();
      pieza(horno, '#fafaf7', 0.52, 0.42, 0.02, 0, 0, 0);
      pieza(horno, '#3a3a3c', 0.38, 0.24, 0.006, 0, 0.08, 0.012, { roughness: 0.2 });
      tirador(horno, 0, 0.38, 0.02, 0.4);
      horno.position.set(0, 0.66, 0.285);
      grupo.add(movil(horno, 'rotation.x', 0, 1.45));
      for (const x of [-0.12, 0, 0.1]) cilindro(grupo, '#e4e2da', 0.022, 0.02, 0.022, x, 1.14, 0.29).rotation.x = Math.PI / 2;
      // Hueco del microondas.
      pieza(grupo, '#f4f3ef', 0.54, 0.4, 0.02, 0, 1.26, 0.268);
      pieza(grupo, '#fafaf7', 0.46, 0.28, 0.05, 0, 1.3, 0.27);
      pieza(grupo, '#2a2927', 0.27, 0.19, 0.006, -0.07, 1.345, 0.297, { roughness: 0.2 });
      const puerta = puertaLisa(MENTA, 0.53, 0.6, true);
      puerta.children[0].children[1].visible = false;
      tirador(puerta.children[0], 0.265, 0.05, 0.02);
      puerta.position.set(-0.265, 1.69, 0.272);
      grupo.add(puerta);
    },
  },
  frigorifico: {
    nombre: 'Frigorífico', ancho: 0.55, fondo: 0.62, alto: 1.85,
    construir(grupo) {
      const blanco = '#f6f5f1';
      pieza(grupo, '#e6e5e0', 0.55, 1.85, 0.54, 0, 0, -0.04);
      for (const [y, alto] of [[0.03, 0.62], [0.67, 1.17]]) {
        const puerta = puertaLisa(blanco, 0.55, alto, true, 0.05);
        puerta.children[0].children[1].visible = false;
        puerta.position.set(-0.275, y, 0.255);
        grupo.add(puerta);
      }
      pieza(grupo, '#b9bbbd', 0.12, 0.18, 0.01, -0.05, 1.05, 0.285);
      return [{ x: 0, y: 1.85, ancho: 0.55, fondo: 0.62 }];
    },
  },
  mueble_alto: {
    nombre: 'Mueble alto', ancho: 0.6, fondo: 0.35, alto: 0.7, apoyado: true,
    construir(grupo) {
      const superficies = carcasa(grupo, '#f1f0ec', 0.6, 0.7, 0.32, [0.35]);
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(MENTA, 0.295, 0.68, izquierda);
        puerta.children[0].children[1].visible = false;
        tirador(puerta.children[0], 0.2, 0.06, izquierda ? 0.02 : -0.02, 0.1);
        puerta.position.set(izquierda ? -0.298 : 0.298, 0.01, 0.17);
        grupo.add(puerta);
      }
      return superficies;
    },
  },
  campana: {
    nombre: 'Campana con armario', ancho: 0.6, fondo: 0.35, alto: 0.95, apoyado: true,
    construir(grupo) {
      const blanco = '#f1f0ec';
      const caja = new THREE.Group();
      caja.position.y = 0.25;
      grupo.add(caja);
      const superficies = carcasa(caja, blanco, 0.6, 0.7, 0.32, [0.35]).map((s) => ({ ...s, y: s.y + 0.25 }));
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(blanco, 0.295, 0.68, izquierda);
        puerta.position.set(izquierda ? -0.298 : 0.298, 0.01, 0.17);
        caja.add(puerta);
      }
      const visera = pieza(grupo, blanco, 0.6, 0.22, 0.03, 0, 0.02, 0.2);
      visera.rotation.x = 0.5;
      pieza(grupo, '#dddcd6', 0.6, 0.04, 0.34, 0, 0.21, 0);
      return superficies;
    },
  },
  alacena: {
    nombre: 'Alacena de pino', ancho: 0.95, fondo: 0.45, alto: 2.0,
    construir(grupo) {
      const pino = '#c98a4b';
      const claro = '#d39a5c';
      const superficies = carcasa(grupo, pino, 0.92, 0.88, 0.43, [0.4]);
      pieza(grupo, pino, 0.98, 0.04, 0.47, 0, 0.88, 0);
      for (const x of [-0.23, 0.23]) {
        cajonFrente(grupo, claro, 0.44, 0.16, x, 0.7, 0.225);
        const puerta = puertaLisa(pino, 0.445, 0.62, x < 0, 0.02, claro);
        puerta.position.set(x < 0 ? -0.455 : 0.455, 0.06, 0.225);
        grupo.add(puerta);
      }
      // Cuerpo alto: dos puertas de cristal ámbar y dos baldas abiertas con barandilla.
      const z = -0.075;
      for (const x of [-0.45, 0.45]) pieza(grupo, pino, 0.02, 1.08, 0.3, x, 0.92, z);
      pieza(grupo, pino, 0.9, 1.08, 0.008, 0, 0.92, -0.221);
      for (const y of [1.2, 1.5, 1.74, 1.98]) {
        pieza(grupo, pino, 0.9, 0.02, 0.3, 0, y, z);
        if (y < 1.9) superficies.push({ x: 0, y: y + 0.02, ancho: 0.88, fondo: 0.3 });
        if (y > 1.4 && y < 1.9) pieza(grupo, pino, 0.88, 0.015, 0.015, 0, y + 0.08, 0.065);
      }
      superficies.push({ x: 0, y: 0.92, ancho: 0.88, fondo: 0.3 });
      for (const izquierda of [true, false]) {
        const puerta = puertaDeCristal(pino, 0.44, 0.58, izquierda);
        puerta.children[0].children[4].material = material('#d9a441', { transparent: true, opacity: 0.45, roughness: 0.2 });
        puerta.position.set(izquierda ? -0.44 : 0.44, 0.92, 0.085);
        grupo.add(puerta);
      }
      return superficies;
    },
  },
  carrito_pino: {
    nombre: 'Carrito de pino', ancho: 0.45, fondo: 0.4, alto: 0.85,
    construir(grupo) {
      const pino = '#c98a4b';
      const superficies = [{ x: 0, y: 0.85, ancho: 0.45, fondo: 0.4 }];
      for (const x of [-0.2, 0.2]) for (const z of [-0.17, 0.17]) {
        pieza(grupo, pino, 0.04, 0.76, 0.04, x, 0.06, z);
        pieza(grupo, '#2f2f2f', 0.04, 0.06, 0.05, x, 0, z);
      }
      pieza(grupo, pino, 0.45, 0.03, 0.4, 0, 0.82, 0);
      cajonFrente(grupo, pino, 0.36, 0.1, 0, 0.7, 0.19);
      for (const y of [0.12, 0.3, 0.48]) {
        pieza(grupo, '#8d8f91', 0.36, 0.01, 0.34, 0, y, 0, { metalness: 0.6, roughness: 0.4 });
        pieza(grupo, pino, 0.36, 0.035, 0.03, 0, y + 0.1, 0.185);
        superficies.push({ x: 0, y: y + 0.01, ancho: 0.36, fondo: 0.34 });
      }
      return superficies;
    },
  },
  estanteria_cocina: {
    nombre: 'Estantería de cocina', ancho: 0.9, fondo: 0.4, alto: 1.7,
    construir(grupo) {
      const blanco = '#eeeeea';
      const madera = '#d8b98a';
      const superficies = [];
      for (const x of [-0.43, 0.43]) {
        pieza(grupo, blanco, 0.03, 1.7, 0.03, x, 0, -0.185);
        pieza(grupo, blanco, 0.03, 0.86, 0.03, x, 0, 0.185);
      }
      pieza(grupo, blanco, 0.025, 0.86, 0.025, 0, 0, 0.185);
      for (const [y, fondo, z] of [[0.12, 0.38, 0], [0.45, 0.38, 0], [0.86, 0.4, 0], [1.62, 0.22, -0.09]]) {
        pieza(grupo, madera, 0.9, 0.025, fondo, 0, y, z);
        superficies.push({ x: 0, y: y + 0.025, ancho: 0.9, fondo });
      }
      for (const y of [1.2, 1.4]) pieza(grupo, blanco, 0.84, 0.012, 0.012, 0, y, -0.185);
      return superficies;
    },
  },
  zapatero: {
    nombre: 'Zapatero', ancho: 0.6, fondo: 0.26, alto: 1.25,
    construir(grupo) {
      patasRoble(grupo, 0.58, 0.22, 0.1);
      const cuerpo = new THREE.Group();
      cuerpo.position.set(0, 0.1, -0.01);
      grupo.add(cuerpo);
      carcasa(cuerpo, ROBLE, 0.6, 1.13, 0.22, [0.375, 0.745]);
      pieza(grupo, ROBLE, 0.62, 0.02, 0.26, 0, 1.23, 0);
      // Tres trampillas abatibles con su bandeja para los zapatos; la de arriba, de rejilla.
      for (let i = 0; i < 3; i++) {
        const trampilla = new THREE.Group();
        frenteEnmarcado(trampilla, 0.57, 0.355, i === 2);
        pieza(trampilla, ROBLE, 0.52, 0.01, 0.15, 0, 0.02, -0.085);
        pieza(trampilla, ROBLE, 0.52, 0.16, 0.01, 0, 0.02, -0.16);
        for (const x of [-0.26, 0.26]) pieza(trampilla, ROBLE, 0.01, 0.2, 0.15, x, 0.02, -0.085);
        trampilla.position.set(0, 0.012 + i * 0.37, 0.12);
        cuerpo.add(movil(trampilla, 'rotation.x', 0, 0.75));
      }
      return [{ x: 0, y: 1.25, ancho: 0.6, fondo: 0.26 }];
    },
  },
  aparador: {
    nombre: 'Aparador', ancho: 1.5, fondo: 0.4, alto: 0.86,
    construir(grupo) {
      patasRoble(grupo, 1.46, 0.34, 0.08);
      const cuerpo = new THREE.Group();
      cuerpo.position.y = 0.08;
      grupo.add(cuerpo);
      // Arriba, tres cajones de rejilla; debajo, tres huecos con balda detrás de cada puerta.
      const superficies = carcasa(cuerpo, ROBLE, 1.5, 0.76, 0.38, [0.27, 0.52]).map((s) => ({ ...s, y: s.y + 0.08 }));
      pieza(grupo, ROBLE, 1.54, 0.02, 0.42, 0, 0.84, 0);
      for (const x of [-0.245, 0.245]) pieza(cuerpo, ROBLE, 0.02, 0.7, 0.36, x, 0.06, 0);
      for (const x of [-0.49, 0, 0.49]) {
        const cajon = new THREE.Group();
        const frente = new THREE.Group();
        frenteEnmarcado(frente, 0.475, 0.19, true);
        frente.position.z = 0.19;
        cajon.add(frente);
        pieza(cajon, ROBLE, 0.43, 0.012, 0.34, 0, 0.02, 0);
        for (const lado of [-0.21, 0.21]) pieza(cajon, ROBLE, 0.012, 0.12, 0.34, lado, 0.02, 0);
        pieza(cajon, ROBLE, 0.43, 0.12, 0.012, 0, 0.02, -0.165);
        cajon.position.set(x, 0.545, 0.012);
        cuerpo.add(movil(cajon, 'position.z', 0.012, 0.28));
        const izquierda = x <= 0;
        const eje = new THREE.Group();
        const hoja = new THREE.Group();
        frenteEnmarcado(hoja, 0.475, 0.475, false);
        hoja.position.x = izquierda ? 0.2375 : -0.2375;
        eje.add(hoja);
        eje.position.set(izquierda ? x - 0.2375 : x + 0.2375, 0.065, 0.202);
        cuerpo.add(movil(eje, 'rotation.y', 0, izquierda ? -1.5 : 1.5));
      }
      superficies.push({ x: 0, y: 0.86, ancho: 1.5, fondo: 0.4 });
      return superficies;
    },
  },
  ajedrez: {
    nombre: 'Ajedrez', ancho: 0.34, fondo: 0.34, alto: 0.12, sobremesa: true,
    construir(grupo) {
      const azul = '#6ea6e0';
      const blanco = '#f4f0e8';
      cieloTablero ||= lienzoCielo(1024, true);
      cieloCaja ||= lienzoCielo(256, false);
      // Caja azul con el cielo impreso en los cantos y un rebaje donde encaja el tablero.
      const franja = cieloCaja.clone();
      franja.repeat.set(1, 0.11);
      franja.offset.set(0, 0.4);
      franja.needsUpdate = true;
      const lado = new THREE.MeshStandardMaterial({ map: franja, roughness: 0.4 });
      const tapa = material('#6ea6e0', { roughness: 0.45 });
      const caja = new THREE.Mesh(cubo, [lado, lado, tapa, tapa, lado, lado]);
      caja.scale.set(0.34, 0.036, 0.34);
      caja.position.y = 0.018;
      caja.castShadow = true;
      caja.receiveShadow = true;
      grupo.add(caja);
      pieza(grupo, '#5b95d2', 0.326, 0.004, 0.326, 0, 0.036, 0, { roughness: 0.45 });
      // Tablero de metacrilato brillante.
      const canto = material('#e9f2fa', { roughness: 0.2 });
      const cara = new THREE.MeshPhysicalMaterial({ map: cieloTablero, roughness: 0.22, clearcoat: 1, clearcoatRoughness: 0.08 });
      const tablero = new THREE.Mesh(cubo, [canto, canto, cara, canto, canto, canto]);
      tablero.scale.set(0.304, 0.009, 0.304);
      tablero.position.y = 0.0445;
      tablero.castShadow = true;
      tablero.receiveShadow = true;
      grupo.add(tablero);
      const casilla = 0.304 / 8;
      const orden = ['torre', 'caballo', 'alfil', 'dama', 'rey', 'alfil', 'caballo', 'torre'];
      const poner = (color, tipo, columna, fila, delante) =>
        figura(grupo, color, tipo, (columna - 3.5) * casilla, 0.049, (fila - 3.5) * casilla, delante);
      for (let columna = 0; columna < 8; columna++) {
        poner(azul, orden[columna], columna, 0, true);
        poner(azul, 'peon', columna, 1, true);
        poner(blanco, 'peon', columna, 6, false);
        poner(blanco, orden[columna], columna, 7, false);
      }
    },
  },
  vitrina_illa: {
    nombre: 'Vitrina verde Illa', ancho: 0.9, fondo: 0.4, alto: 1.606,
    construir(grupo) {
      const verde = '#8c9a86';
      const oscuro = '#4c5e4e';
      const fresno = '#dcc9a4';
      pieza(grupo, oscuro, 0.86, 0.09, 0.36, 0, 0, 0);
      const cuerpo = new THREE.Group();
      cuerpo.position.y = 0.09;
      grupo.add(cuerpo);
      const alto = 1.516;
      pieza(cuerpo, verde, 0.025, alto, 0.4, -0.4375, 0, 0);
      pieza(cuerpo, verde, 0.025, alto, 0.4, 0.4375, 0, 0);
      pieza(cuerpo, verde, 0.9, 0.03, 0.4, 0, alto - 0.03, 0);
      pieza(cuerpo, verde, 0.85, 0.04, 0.4, 0, 0, 0);
      pieza(cuerpo, fresno, 0.85, alto - 0.07, 0.01, 0, 0.04, -0.19);
      pieza(cuerpo, fresno, 0.02, alto - 0.07, 0.33, 0, 0.04, -0.02);
      // Seis estantes de fresno: tres a cada lado del montante central.
      const superficies = [];
      for (const x of [-0.2125, 0.2125]) {
        superficies.push({ x, y: 0.13, ancho: 0.4, fondo: 0.33 });
        for (let i = 1; i <= 3; i++) {
          const y = 0.04 + i * 0.36;
          pieza(cuerpo, fresno, 0.405, 0.018, 0.33, x, y, -0.02);
          superficies.push({ x, y: y + 0.108, ancho: 0.4, fondo: 0.33 });
        }
      }
      // Dos puertas correderas de cristal, una por delante de la otra.
      for (const izquierda of [true, false]) {
        const puerta = new THREE.Group();
        const a = 0.445;
        const h = alto - 0.08;
        const m = 0.035;
        pieza(puerta, oscuro, m, h, 0.016, -a / 2 + m / 2, 0, 0);
        pieza(puerta, oscuro, m, h, 0.016, a / 2 - m / 2, 0, 0);
        pieza(puerta, oscuro, a - m * 2, m, 0.016, 0, 0, 0);
        pieza(puerta, oscuro, a - m * 2, m, 0.016, 0, h - m, 0);
        pieza(puerta, '#cfe2e6', a - m * 2, h - m * 2, 0.005, 0, m, 0, { transparent: true, opacity: 0.22, roughness: 0.1 });
        const x = izquierda ? -0.2125 : 0.2125;
        puerta.position.set(x, 0.045, izquierda ? 0.172 : 0.19);
        cuerpo.add(movil(puerta, 'position.x', x, -x));
      }
      superficies.push({ x: 0, y: 1.606, ancho: 0.9, fondo: 0.4 });
      return superficies;
    },
  },
  mesa_elevable: {
    nombre: 'Mesa de centro elevable', ancho: 1.1, fondo: 0.555, alto: 0.4,
    construir(grupo) {
      const r = 0.2775;
      const recto = 1.1 - r * 2;
      const nogal = veteado('#8f5f3e');
      const interior = veteado('#a87b55');
      const acero = material('#2b2a29', { metalness: 0.7, roughness: 0.35 });
      const tabla = (padre, mat, ancho, alto, fondo, x, y, z) => {
        const malla = sombra(new THREE.Mesh(cubo, mat), padre);
        malla.scale.set(ancho, alto, fondo);
        malla.position.set(x, y + alto / 2, z);
        return malla;
      };
      // Tablero con forma de píldora y canto redondeado.
      const pildora = (radio) => {
        const f = new THREE.Shape();
        f.moveTo(-recto / 2, -radio);
        f.lineTo(recto / 2, -radio);
        f.absarc(recto / 2, 0, radio, -Math.PI / 2, Math.PI / 2, false);
        f.lineTo(-recto / 2, radio);
        f.absarc(-recto / 2, 0, radio, Math.PI / 2, Math.PI * 1.5, false);
        return f;
      };
      const tablero = (padre, radio, grosor, bisel, mat, y) => {
        const geometria = new THREE.ExtrudeGeometry(pildora(radio - bisel), { depth: grosor - bisel * 2, bevelEnabled: true,
          bevelThickness: bisel, bevelSize: bisel, bevelSegments: 4, curveSegments: 28 });
        geometria.rotateX(-Math.PI / 2);
        const malla = sombra(new THREE.Mesh(geometria, mat), padre);
        malla.position.y = y + bisel;
        return malla;
      };
      // Zócalo remetido y suelo del mueble.
      tablero(grupo, r - 0.035, 0.03, 0.003, material('#3c2a1e', { roughness: 0.7 }), 0);
      tablero(grupo, r - 0.004, 0.022, 0.004, nogal, 0.03);
      // Extremos curvos de lamas verticales, con un tambor oscuro detrás para que no se vea a través.
      const lama = new THREE.CylinderGeometry(0.0155, 0.0155, 0.318, 12);
      const tonos = [veteado('#8f5f3e'), veteado('#99684a'), veteado('#85573a')];
      for (const lado of [-1, 1]) {
        const tambor = sombra(new THREE.Mesh(new THREE.CylinderGeometry(r - 0.02, r - 0.02, 0.318, 32, 1, false,
          lado > 0 ? 0 : Math.PI, Math.PI), material('#5a3b27', { roughness: 0.8 })), grupo);
        tambor.position.set(lado * recto / 2, 0.052 + 0.159, 0);
        for (let i = 0; i <= 26; i++) {
          const angulo = -Math.PI / 2 + i * Math.PI / 26;
          const malla = sombra(new THREE.Mesh(lama, tonos[i % 3]), grupo);
          malla.position.set(lado * (recto / 2 + Math.cos(angulo) * (r - 0.018)), 0.052 + 0.159, Math.sin(angulo) * (r - 0.018));
        }
      }
      // Hueco abierto de abajo con su balda extraíble.
      const balda = new THREE.Group();
      tabla(balda, interior, recto - 0.01, 0.016, 0.5, 0, 0, 0);
      tabla(balda, nogal, recto - 0.01, 0.03, 0.014, 0, 0, 0.25);
      balda.position.set(0, 0.056, 0);
      grupo.add(movil(balda, 'position.z', 0, 0.3));
      for (const x of [-recto / 2, recto / 2]) tabla(grupo, nogal, 0.018, 0.118, 0.5, x, 0.052, 0);
      // Cajón de arriba, que queda oculto bajo la tapa: fondo, frentes, costados y cerco.
      tabla(grupo, interior, recto + 0.02, 0.016, 0.52, 0, 0.17, 0);
      for (const z of [-r + 0.016, r - 0.016]) tabla(grupo, nogal, recto + 0.02, 0.2, 0.02, 0, 0.17, z);
      for (const x of [-recto / 2, recto / 2]) tabla(grupo, interior, 0.016, 0.184, 0.5, x, 0.186, 0);
      for (const z of [-r + 0.016, r - 0.016]) tabla(grupo, material('#6f4830'), recto + 0.02, 0.004, 0.006, 0, 0.19, z + Math.sign(z) * 0.012);
      // Tapa elevable con sus pletinas de acero por debajo.
      const tapa = new THREE.Group();
      tablero(tapa, r, 0.028, 0.007, veteado('#8f5f3e', 0.38), 0);
      for (const x of [-0.19, 0.19]) tabla(tapa, acero, 0.03, 0.004, 0.36, x, -0.004, -0.045);
      grupo.add(tapa);
      // Mecanismo: dos brazos paralelos por lado que giran y llevan la tapa hacia arriba y hacia delante, y su muelle de gas.
      const largo = 0.26;
      const cerrado = Math.PI - Math.asin(0.05 / largo);
      const abierto = THREE.MathUtils.degToRad(72);
      const brazos = [];
      for (const x of [-0.19, 0.19]) {
        tabla(grupo, acero, 0.03, 0.004, 0.3, x, 0.186, 0.07);
        for (const z of [0, 0.14]) {
          tabla(grupo, acero, 0.026, 0.13, 0.03, x, 0.19, z);
          const brazo = new THREE.Group();
          const barra = sombra(new THREE.Mesh(cubo, acero), brazo);
          barra.scale.set(0.008, 0.022, largo);
          barra.position.z = largo / 2;
          for (const d of [0, largo]) {
            const eje = sombra(new THREE.Mesh(new THREE.CylinderGeometry(0.009, 0.009, 0.03, 10), material('#8d8f92', { metalness: 0.8, roughness: 0.3 })), brazo);
            eje.rotation.z = Math.PI / 2;
            eje.position.z = d;
          }
          brazo.position.set(x + Math.sign(x) * 0.018, 0.315, z);
          grupo.add(brazo);
          brazos.push(brazo);
        }
        const muelle = new THREE.Group();
        const cuerpo = sombra(new THREE.Mesh(new THREE.CylinderGeometry(0.009, 0.009, 0.14, 10), acero), muelle);
        cuerpo.rotation.x = Math.PI / 2;
        cuerpo.position.z = 0.07;
        const vastago = sombra(new THREE.Mesh(new THREE.CylinderGeometry(0.004, 0.004, 0.2, 8), material('#c9cbce', { metalness: 0.9, roughness: 0.2 })), muelle);
        vastago.rotation.x = Math.PI / 2;
        vastago.position.z = 0.12;
        muelle.position.set(x - Math.sign(x) * 0.012, 0.215, 0.2);
        grupo.add(muelle);
        brazos.push(muelle);
      }
      const mover = (t) => {
        const angulo = THREE.MathUtils.lerp(cerrado, abierto, t);
        tapa.position.set(0, 0.372 + largo * (Math.sin(angulo) - Math.sin(cerrado)), largo * (Math.cos(angulo) - Math.cos(cerrado)));
        brazos.forEach((brazo, i) => {
          // Los muelles (uno cada tres piezas) apuntan desde su anclaje al brazo trasero.
          if (i % 3 === 2) brazo.rotation.x = -Math.atan2(0.315 + 0.6 * largo * Math.sin(angulo) - 0.215, 0.6 * largo * Math.cos(angulo) - 0.2);
          else brazo.rotation.x = -angulo;
        });
      };
      mover(0);
      movil(tapa, mover, 0, 1);
      return [{ x: 0, y: 0.4, ancho: 1.1, fondo: 0.555 }, { x: 0, y: 0.186, ancho: recto, fondo: 0.5 }];
    },
  },
  katana: {
    nombre: 'Katana', ancho: 1.02, fondo: 0.14, alto: 0.2, sobremesa: true,
    construir(grupo) {
      const madera = '#6b4226';
      const negro = '#17171a';
      const plata = { metalness: 0.85, roughness: 0.3 };
      // Soporte de madera con dos brazos.
      pieza(grupo, madera, 0.34, 0.02, 0.12, 0, 0, 0);
      pieza(grupo, madera, 0.3, 0.1, 0.015, 0, 0.02, -0.02);
      for (const x of [-0.15, 0.15]) {
        pieza(grupo, madera, 0.03, 0.13, 0.03, x, 0.02, 0);
        pieza(grupo, madera, 0.03, 0.03, 0.07, x, 0.1, 0.03);
        pieza(grupo, madera, 0.03, 0.035, 0.015, x, 0.13, 0.058);
      }
      // Katana tumbada: vaina negra, guarda y empuñadura trenzada con remates plateados.
      const sable = new THREE.Group();
      const tramo = (color, radio, largo, x, extra) => {
        const malla = cilindro(sable, color, radio, largo, radio * 0.75, x, 0, 0, extra);
        malla.rotation.z = Math.PI / 2;
        malla.position.set(x, 0, 0);
        return malla;
      };
      tramo(negro, 0.016, 0.7, 0.14, { roughness: 0.35 });
      tramo('#c9c9cc', 0.017, 0.03, 0.47, plata);
      tramo('#c9c9cc', 0.018, 0.035, -0.02, plata);
      tramo('#c9c9cc', 0.045, 0.008, -0.215, plata);
      tramo('#b08d3c', 0.019, 0.012, -0.226, { metalness: 0.7, roughness: 0.35 });
      tramo('#222226', 0.017, 0.25, -0.357, { roughness: 0.8 });
      for (let i = 0; i < 6; i++) tramo('#3a3a40', 0.0185, 0.012, -0.25 - i * 0.04, { roughness: 0.7 });
      tramo('#c9c9cc', 0.019, 0.025, -0.492, plata);
      sable.position.set(0, 0.148, 0.03);
      sable.rotation.z = 0.012;
      grupo.add(sable);
    },
  },
  estante_encimera: {
    nombre: 'Estante de encimera', ancho: 0.42, fondo: 0.24, alto: 0.42, sobremesa: true,
    construir(grupo) {
      const blanco = '#f4f3ef';
      const bambu = '#dcb97c';
      for (const x of [-0.205, 0.205]) {
        for (const z of [-0.11, 0.11]) pieza(grupo, blanco, 0.006, 0.42, 0.025, x, 0, z, { roughness: 0.4 });
        pieza(grupo, blanco, 0.006, 0.025, 0.245, x, 0.395, 0, { roughness: 0.4 });
        pieza(grupo, blanco, 0.006, 0.006, 0.245, x, 0, 0, { roughness: 0.4 });
      }
      pieza(grupo, bambu, 0.4, 0.012, 0.22, 0, 0.1, 0);
      pieza(grupo, bambu, 0.4, 0.012, 0.22, 0, 0.27, 0);
      return [{ x: 0, y: 0.112, ancho: 0.4, fondo: 0.22 }, { x: 0, y: 0.282, ancho: 0.4, fondo: 0.22 }];
    },
  },
  lampara_mimbre: {
    nombre: 'Lámpara de mimbre', ancho: 0.86, fondo: 0.86, alto: 1.05, apoyado: true,
    construir(grupo) {
      // La misma lámpara del visor anterior: dos pantallas trenzadas de mimbre, aros, florón y cable.
      const mimbre2 = new THREE.MeshStandardMaterial({ color: '#c9933f', roughness: 0.85, side: THREE.DoubleSide });
      const borde = new THREE.MeshStandardMaterial({ color: '#9a6a30', roughness: 0.88 });
      const escayola = new THREE.MeshStandardMaterial({ color: '#e9e4db', roughness: 0.93 });
      const cable = new THREE.MeshStandardMaterial({ color: '#282522', roughness: 0.78 });
      const base = 2.05;
      const anillo = (radio, altura, grosor, mat) => {
        const malla = new THREE.Mesh(new THREE.TorusGeometry(radio, grosor, 6, 80), mat);
        malla.rotation.x = Math.PI / 2;
        malla.position.y = altura - base;
        grupo.add(malla);
      };
      const trenzado = (perfil, cuantos, vuelta) => {
        const radioEn = (altura) => {
          for (let i = 1; i < perfil.length; i++) {
            if (altura <= perfil[i][0]) {
              const [y1, r1] = perfil[i - 1];
              const [y2, r2] = perfil[i];
              return THREE.MathUtils.lerp(r1, r2, (altura - y1) / (y2 - y1));
            }
          }
          return perfil[perfil.length - 1][1];
        };
        const hebras = [];
        for (const sentido of [-1, 1]) {
          for (let n = 0; n < cuantos; n++) {
            const puntos = [];
            for (let paso = 0; paso <= 14; paso++) {
              const avance = paso / 14;
              const altura = THREE.MathUtils.lerp(perfil[0][0], perfil[perfil.length - 1][0], avance);
              const angulo = n * Math.PI * 2 / cuantos + sentido * vuelta * avance;
              puntos.push(new THREE.Vector3(radioEn(altura) * Math.cos(angulo), altura - base, radioEn(altura) * Math.sin(angulo)));
            }
            hebras.push(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(puntos), 14, 0.0028, 4, false));
          }
        }
        grupo.add(new THREE.Mesh(mergeGeometries(hebras), mimbre2));
      };
      const medallon = new THREE.Mesh(new THREE.CylinderGeometry(0.15, 0.15, 0.025, 48), escayola);
      medallon.position.y = 3.085 - base;
      grupo.add(medallon);
      anillo(0.126, 3.068, 0.006, escayola);
      anillo(0.079, 3.058, 0.005, escayola);
      grupo.add(new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3([new THREE.Vector3(0, 3.045 - base, 0),
        new THREE.Vector3(0.025, 2.95 - base, 0), new THREE.Vector3(0.04, 2.82 - base, 0.005), new THREE.Vector3(0, 2.72 - base, 0)]), 24, 0.004, 6, false), cable));
      trenzado([[2.29, 0.405], [2.43, 0.425], [2.60, 0.375], [2.71, 0.285]], 58, 0.68);
      anillo(0.285, 2.71, 0.009, borde);
      anillo(0.425, 2.43, 0.007, mimbre2);
      anillo(0.405, 2.29, 0.013, borde);
      trenzado([[2.055, 0.305], [2.18, 0.325], [2.37, 0.315]], 50, 0.62);
      anillo(0.315, 2.37, 0.009, borde);
      anillo(0.305, 2.055, 0.013, borde);
      // Fondo de la pantalla de abajo: rejilla de hebras cruzadas.
      const hebras = [];
      for (const diagonal of [-1, 1]) {
        for (let n = -8; n <= 8; n++) {
          const alcance = Math.sqrt(0.285 ** 2 - (n * 0.035) ** 2);
          const hebra = new THREE.CylinderGeometry(0.0025, 0.0025, alcance * 2, 5);
          hebra.rotateZ(Math.PI / 2);
          hebra.translate(0, 0, n * 0.035);
          hebra.rotateY(diagonal * Math.PI / 4);
          hebra.translate(0, 2.057 - base, 0);
          hebras.push(hebra);
        }
      }
      grupo.add(new THREE.Mesh(mergeGeometries(hebras), mimbre2));
      const casquillo = new THREE.Mesh(new THREE.CylinderGeometry(0.035, 0.035, 0.08, 16), cable);
      casquillo.position.y = 2.69 - base;
      grupo.add(casquillo);
      bombilla(grupo, 0.055, 2.58 - base, '#fff1cf');
    },
  },
  lampara_cristal: {
    nombre: 'Lámpara de cristal', ancho: 0.42, fondo: 0.42, alto: 1.05, apoyado: true,
    construir(grupo) {
      const laton = '#b39a55';
      floron(grupo, 1.05, 0.05, laton);
      cadena(grupo, 0.32, 1.02);
      // Corona de latón con puntas y tres pisos de lágrimas.
      aro(grupo, laton, 0.205, 0.03, 0.27);
      for (let i = 0; i < 28; i++) {
        const angulo = i / 28 * Math.PI * 2;
        const punta = new THREE.Mesh(conoPunta, material(laton, { metalness: 0.7, roughness: 0.4 }));
        punta.scale.set(0.014, 0.045, 0.006);
        punta.position.set(Math.cos(angulo) * 0.212, 0.32, Math.sin(angulo) * 0.212);
        punta.rotation.y = -angulo + Math.PI / 2;
        punta.rotation.z = 0;
        grupo.add(punta);
      }
      cortina(grupo, 0.2, 0.17, 0.1, '#eef6ff');
      cortina(grupo, 0.15, 0.08, 0.11, '#eef6ff');
      cortina(grupo, 0.1, 0.0, 0.1, '#eef6ff');
      bombilla(grupo, 0.05, 0.16, '#f4f8ff');
    },
  },
  lampara_cristal_grande: {
    nombre: 'Lámpara de cristal grande', ancho: 0.7, fondo: 0.7, alto: 1.0, apoyado: true,
    construir(grupo) {
      const laton = '#a98f4e';
      floron(grupo, 1.0, 0.14);
      cilindro(grupo, laton, 0.035, 0.06, 0.035, 0, 0.9, 0, { metalness: 0.7, roughness: 0.4 });
      cadena(grupo, 0.38, 0.9);
      // Corona calada con cabujones y pisos de lágrimas que se van cerrando en cono.
      aro(grupo, laton, 0.335, 0.012, 0.33);
      aro(grupo, laton, 0.335, 0.012, 0.385);
      for (let i = 0; i < 18; i++) {
        const angulo = i / 18 * Math.PI * 2;
        const x = Math.cos(angulo) * 0.337;
        const z = Math.sin(angulo) * 0.337;
        const flor = new THREE.Mesh(esfera, material(laton, { metalness: 0.7, roughness: 0.4 }));
        flor.scale.set(0.03, 0.03, 0.012);
        flor.position.set(x, 0.364, z);
        flor.rotation.y = -angulo + Math.PI / 2;
        grupo.add(flor);
        const cabujon = new THREE.Mesh(esfera, material('#fff3da', { roughness: 0.1, emissive: '#ffd9a0', emissiveIntensity: 0.6 }));
        cabujon.scale.setScalar(0.014);
        cabujon.position.set(x * 1.03, 0.364, z * 1.03);
        grupo.add(cabujon);
      }
      for (let i = 0; i < 8; i++) cortina(grupo, 0.33 - i * 0.04, 0.275 - i * 0.036, 0.06, '#fff0d2');
      const gota = new THREE.Mesh(esfera, material('#fff3da', { roughness: 0.1, emissive: '#ffd9a0', emissiveIntensity: 0.6 }));
      gota.scale.set(0.022, 0.03, 0.022);
      gota.position.y = 0.02;
      grupo.add(gota);
      bombilla(grupo, 0.07, 0.3, '#ffe2b0');
    },
  },
  lampara_globo: {
    nombre: 'Lámpara de globo', ancho: 0.42, fondo: 0.42, alto: 1.1, apoyado: true,
    construir(grupo) {
      const laton = material('#9c8246', { metalness: 0.7, roughness: 0.4, side: THREE.DoubleSide });
      floron(grupo, 1.1, 0.05, '#9c8246');
      cadena(grupo, 0.46, 1.07);
      torneado(grupo, [[0.0, 0.47], [0.03, 0.465], [0.06, 0.44], [0.085, 0.41], [0.09, 0.385], [0.07, 0.375],
        [0.085, 0.36], [0.1, 0.33], [0.105, 0.31]], laton);
      // Tulipa de cristal esmerilado con rosas grabadas, abierta por abajo.
      const cristal = new THREE.MeshStandardMaterial({ color: '#f6f4ee', map: texturaRosas(), transparent: true, opacity: 0.88,
        roughness: 0.35, side: THREE.DoubleSide, emissive: '#ffe6bd', emissiveIntensity: 0.45 });
      torneado(grupo, [[0.105, 0.31], [0.15, 0.295], [0.19, 0.26], [0.21, 0.21], [0.205, 0.16], [0.18, 0.115],
        [0.15, 0.09], [0.14, 0.085]], cristal);
      cilindro(grupo, '#9c8246', 0.028, 0.1, 0.028, 0, 0.02, 0, { metalness: 0.7, roughness: 0.4 });
      for (let i = 0; i < 3; i++) {
        const angulo = i / 3 * Math.PI * 2;
        cilindro(grupo, '#9c8246', 0.006, 0.09, 0.006, Math.cos(angulo) * 0.06, 0.03, Math.sin(angulo) * 0.06, { metalness: 0.7, roughness: 0.4 });
      }
      cilindro(grupo, '#9c8246', 0.012, 0.03, 0.012, 0, 0, 0, { metalness: 0.7, roughness: 0.4 });
      bombilla(grupo, 0.05, 0.2, '#ffe9c4');
    },
  },
  lampara_rosquilla: {
    nombre: 'Lámpara rosquilla', ancho: 0.38, fondo: 0.38, alto: 0.15, sobremesa: true,
    construir(grupo) {
      const rosca = new THREE.Mesh(new THREE.TorusGeometry(0.113, 0.076, 20, 40), pantallaDeLuz(0.55));
      rosca.rotation.x = Math.PI / 2;
      rosca.scale.set(1, 1, 0.97);
      rosca.position.y = 0.075;
      rosca.castShadow = true;
      grupo.add(rosca);
      encendible(grupo, rosca, 0.16);
      cilindro(grupo, '#e9e6df', 0.05, 0.02, 0.05, 0, 0, 0);
    },
  },
  lampara_bola: {
    nombre: 'Lámpara de bola', ancho: 0.25, fondo: 0.25, alto: 0.25, sobremesa: true,
    construir(grupo) {
      cilindro(grupo, '#ecebe6', 0.06, 0.015, 0.06, 0, 0, 0);
      const bolaLuz = new THREE.Mesh(new THREE.SphereGeometry(0.125, 28, 20), pantallaDeLuz(0.25));
      bolaLuz.position.y = 0.13;
      bolaLuz.castShadow = true;
      grupo.add(bolaLuz);
      encendible(grupo, bolaLuz, 0.2);
    },
  },
  cama_individual: {
    nombre: 'Cama individual', ancho: 0.98, fondo: 2.02, alto: 0.92,
    construir(grupo) {
      const madera = '#c9a271';
      // Cabecero (al fondo) y piecero de madera, largueros y cuatro patas.
      pieza(grupo, madera, 0.98, 0.92, 0.04, 0, 0, -0.99);
      pieza(grupo, madera, 0.98, 0.46, 0.04, 0, 0, 0.99);
      for (const x of [-0.47, 0.47]) pieza(grupo, madera, 0.035, 0.16, 1.94, x, 0.16, 0);
      for (let i = 0; i < 9; i++) pieza(grupo, '#d9c3a0', 0.9, 0.018, 0.07, 0, 0.2, -0.84 + i * 0.21);
      // Colchón, sábana vuelta, edredón y almohada.
      mullido(grupo, '#f1eee6', 0.9, 0.2, 1.9, 0, 0.22, 0, 0.06);
      mullido(grupo, '#7f93a8', 0.94, 0.09, 1.28, 0, 0.36, 0.3, 0.04);
      mullido(grupo, '#f6f4ee', 0.94, 0.07, 0.2, 0, 0.375, -0.42, 0.03);
      const almohada = mullido(grupo, '#fbfaf6', 0.62, 0.11, 0.36, 0, 0.41, -0.72, 0.05);
      almohada.rotation.x = -0.12;
    },
  },
  barra_sonido: {
    nombre: 'Barra de sonido Hisense', ancho: 0.92, fondo: 0.09, alto: 0.06, sobremesa: true,
    construir(grupo) {
      rb(grupo, plasticoNegro(), 0.92, 0.06, 0.09, 0, 0, 0, 0.014);
      // Rejilla de tela en el frente, tapas brillantes y botonera arriba.
      rb(grupo, telaAltavoz(40, 3), 0.85, 0.05, 0.012, 0, 0.005, 0.041, 0.006);
      for (const x of [-0.446, 0.446]) rb(grupo, material('#0c0c0e', { roughness: 0.22 }), 0.03, 0.061, 0.091, x, -0.0005, 0, 0.013);
      rb(grupo, material('#0a0a0c', { roughness: 0.18 }), 0.16, 0.002, 0.05, 0, 0.0592, 0, 0.001);
      for (let i = 0; i < 4; i++) rosca(grupo, material('#3a3a3e', { roughness: 0.4 }), 0.0055, 0.002, -0.045 + i * 0.03, 0.062, 0);
      for (let i = 0; i < 3; i++) rosca(grupo, luzPropia('#ffffff'), 0.0016, 0.001, 0.36 + i * 0.012, 0.03, 0.0473, 'z', 10);
      marca(grupo, 'Hisense', 0.05, 0.011, -0.37, 0.013, 0.0476);
    },
  },
  subwoofer: {
    nombre: 'Subwoofer Hisense', ancho: 0.21, fondo: 0.3, alto: 0.31,
    construir(grupo) {
      const goma = material('#0b0b0c', { roughness: 0.75 });
      rb(grupo, plasticoNegro(), 0.21, 0.3, 0.3, 0, 0.01, 0, 0.018);
      for (const x of [-0.08, 0.08]) for (const z of [-0.12, 0.12]) rosca(grupo, goma, 0.014, 0.012, x, 0.006, z);
      rb(grupo, telaAltavoz(7, 10), 0.17, 0.25, 0.01, 0, 0.035, 0.148, 0.005);
      marca(grupo, 'Hisense', 0.045, 0.01, 0, 0.05, 0.1535);
      // Altavoz lateral: aro, suspensión de goma, cono y tapa central.
      rosca(grupo, goma, 0.09, 0.006, 0.106, 0.16, 0, 'x', 40);
      const borde = new THREE.Mesh(new THREE.TorusGeometry(0.072, 0.009, 10, 40), goma);
      borde.rotation.y = Math.PI / 2;
      borde.position.set(0.109, 0.16, 0);
      grupo.add(borde);
      const cono2 = torneado(grupo, [[0.022, -0.02], [0.045, -0.008], [0.064, 0]], new THREE.MeshStandardMaterial({ color: '#19191c', roughness: 0.7, side: THREE.DoubleSide }));
      cono2.rotation.z = -Math.PI / 2;
      cono2.position.set(0.109, 0.16, 0);
      const tapa = bola(grupo, 0.024, 0.086, 0.16, 0, goma);
      tapa.scale.x = 0.45;
      // Salida de graves detrás.
      rosca(grupo, material('#050506', { roughness: 0.9 }), 0.028, 0.004, 0, 0.1, -0.1505, 'z', 28);
      rosca(grupo, goma, 0.034, 0.003, 0, 0.1, -0.15, 'z', 28);
      return [{ x: 0, y: 0.31, ancho: 0.21, fondo: 0.3 }];
    },
  },
  altavoz_trasero: {
    nombre: 'Altavoz trasero Hisense', ancho: 0.09, fondo: 0.11, alto: 0.145, sobremesa: true,
    construir(grupo) {
      rb(grupo, plasticoNegro(), 0.09, 0.145, 0.11, 0, 0, 0, 0.014);
      rb(grupo, telaAltavoz(4, 7), 0.074, 0.125, 0.008, 0, 0.01, 0.052, 0.004);
      marca(grupo, 'Hisense', 0.03, 0.007, 0, 0.02, 0.0566);
      rosca(grupo, luzPropia('#ffffff'), 0.0014, 0.001, 0.028, 0.02, 0.0562, 'z', 10);
      rosca(grupo, material('#050506', { roughness: 0.9 }), 0.012, 0.003, 0, 0.1, -0.0545, 'z');
    },
  },
  freidora_aire: {
    nombre: 'Freidora de aire Cosori', ancho: 0.5, fondo: 0.42, alto: 0.32, sobremesa: true,
    construir(grupo) {
      const negro = '#1b1b1d';
      blando(grupo, negro, 0.5, 0.31, 0.4, 0, 0.01, -0.01, 0.045);
      for (const x of [-0.2, 0.2]) for (const z of [-0.15, 0.13]) cilindro(grupo, '#0c0c0d', 0.015, 0.012, 0.015, x, 0, z);
      // Panel táctil encendido con temperatura, tiempo y programas.
      pieza(grupo, '#0b0b0c', 0.45, 0.075, 0.006, 0, 0.2225, 0.19, { roughness: 0.12 });
      const [lienzo, c] = lienzo2(704, 112);
      c.fillStyle = '#060607';
      c.fillRect(0, 0, 704, 112);
      c.fillStyle = '#f4f4f6';
      c.font = '700 44px sans-serif';
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.fillText('180°C', 250, 40);
      c.fillText('15:00', 454, 40);
      c.strokeStyle = '#f4f4f6';
      c.lineWidth = 3;
      for (const x of [60, 644]) {
        c.beginPath();
        c.arc(x, 40, 20, 0, 7);
        c.stroke();
      }
      c.font = '600 15px sans-serif';
      c.fillStyle = '#a2a2a8';
      ['Patatas', 'Pollo', 'Pescado', 'Verduras', 'Bacon', 'Recalentar', 'Tostar'].forEach((texto, i) => c.fillText(texto, 60 + i * 97, 92));
      const panel = new THREE.Mesh(new THREE.PlaneGeometry(0.44, 0.07), new THREE.MeshBasicMaterial({ map: pintada(lienzo) }));
      panel.position.set(0, 0.26, 0.1935);
      grupo.add(panel);
      // Rejilla de salida de aire detrás.
      for (let i = 0; i < 9; i++) rb(grupo, material('#0a0a0b', { roughness: 0.8 }), 0.24, 0.005, 0.004, 0, 0.14 + i * 0.012, -0.2105, 0.001);
      const cajon = new THREE.Group();
      blando(cajon, '#222224', 0.46, 0.19, 0.03, 0, 0, 0, 0.012);
      pieza(cajon, '#0a0a0b', 0.3, 0.09, 0.004, 0, 0.075, 0.016, { roughness: 0.08, metalness: 0.3 });
      blando(cajon, '#2c2c2f', 0.2, 0.035, 0.05, 0, 0.022, 0.04, 0.012);
      rb(cajon, material('#b9b9bd', { metalness: 0.85, roughness: 0.25 }), 0.19, 0.004, 0.046, 0, 0.057, 0.04, 0.002);
      pieza(cajon, '#151516', 0.44, 0.15, 0.32, 0, 0.01, -0.175);
      cajon.position.set(0, 0.025, 0.2);
      grupo.add(movil(cajon, 'position.z', 0.2, 0.42));
    },
  },
  cafetera: {
    nombre: "Cafetera De'Longhi Dedica", ancho: 0.15, fondo: 0.33, alto: 0.305, sobremesa: true,
    construir(grupo) {
      const rojo = material('#b3161c', { roughness: 0.3, metalness: 0.35 });
      const cromo = material('#d6d6da', { metalness: 0.5, roughness: 0.3 });
      const negro = plasticoNegro();
      // Cuerpo rojo estrecho con el frente en voladizo sobre la bandeja.
      rb(grupo, rojo, 0.15, 0.3, 0.2, 0, 0, -0.045, 0.022);
      rb(grupo, rojo, 0.15, 0.115, 0.1, 0, 0.185, 0.075, 0.02);
      // Depósito trasero con agua y su tapa.
      pieza(grupo, '#d9e3ea', 0.13, 0.26, 0.05, 0, 0.035, -0.14, { transparent: true, opacity: 0.4, roughness: 0.1 });
      pieza(grupo, '#8fc1e0', 0.12, 0.16, 0.04, 0, 0.04, -0.14, { transparent: true, opacity: 0.45, roughness: 0.1 });
      rb(grupo, negro, 0.134, 0.012, 0.056, 0, 0.293, -0.14, 0.004);
      // Calientatazas cromado con nervios.
      rb(grupo, cromo, 0.146, 0.006, 0.26, 0, 0.3, -0.01, 0.002);
      for (let i = 0; i < 8; i++) rb(grupo, cromo, 0.118, 0.002, 0.006, 0, 0.306, -0.1 + i * 0.027, 0.001);
      // Botonera: placa cromada y tres botones con aro de luz.
      rb(grupo, cromo, 0.132, 0.06, 0.004, 0, 0.225, 0.124, 0.002);
      for (const x of [-0.04, 0, 0.04]) {
        rosca(grupo, luzPropia('#ffffff'), 0.0125, 0.003, x, 0.262, 0.128, 'z');
        rosca(grupo, cromo, 0.0105, 0.006, x, 0.262, 0.129, 'z');
      }
      marca(grupo, "De'Longhi", 0.06, 0.011, 0, 0.237, 0.1283, '#3a3a40');
      // Grupo, portafiltro con dos salidas y mango.
      rosca(grupo, cromo, 0.037, 0.016, 0, 0.178, 0.08);
      rosca(grupo, cromo, 0.034, 0.028, 0, 0.156, 0.08);
      for (const x of [-0.012, 0.012]) rosca(grupo, cromo, 0.007, 0.02, x, 0.134, 0.08);
      const mango = rb(grupo, negro, 0.02, 0.02, 0.1, 0.045, 0.146, 0.115, 0.008);
      mango.rotation.y = 0.75;
      // Base con bandeja de goteo ranurada.
      rb(grupo, rojo, 0.15, 0.05, 0.14, 0, 0, 0.095, 0.012);
      rb(grupo, cromo, 0.136, 0.005, 0.118, 0, 0.05, 0.098, 0.002);
      for (let i = 0; i < 8; i++) rb(grupo, negro, 0.1, 0.001, 0.005, 0, 0.0548, 0.052 + i * 0.013, 0.0004);
      // Vaporizador curvo con su mando lateral.
      curvo(grupo, [[0.076, 0.25, 0.03], [0.094, 0.21, 0.05], [0.097, 0.13, 0.07], [0.092, 0.08, 0.08]], 0.004, cromo);
      rosca(grupo, negro, 0.0065, 0.025, 0.092, 0.07, 0.08);
      rosca(grupo, negro, 0.018, 0.018, 0.083, 0.25, 0.0, 'x');
      rosca(grupo, cromo, 0.012, 0.004, 0.093, 0.25, 0.0, 'x');
    },
  },
  silla_comedor: {
    nombre: 'Silla de comedor', ancho: 0.5, fondo: 0.52, alto: 1.07,
    construir(grupo) {
      const roble = material('#b47238', { roughness: 0.55 });
      const p = silla();
      // Patas delanteras cabriolé y traseras rectas, algo abiertas.
      for (const l of [-1, 1]) {
        const pata = malla(grupo, p.pata, roble, l * 0.2, 0, 0.2);
        pata.scale.x = l;
        const rodilla = malla(grupo, esfera, roble, l * 0.2, 0.39, 0.2);
        rodilla.scale.set(0.03, 0.045, 0.03);
        const trasera = pieza(grupo, '#b47238', 0.035, 0.46, 0.035, l * 0.165, 0, -0.2, { roughness: 0.55 });
        trasera.rotation.x = -0.1;
        trasera.position.z = -0.225;
      }
      malla(grupo, p.marco, roble, 0, 0.455, 0);
      malla(grupo, p.cojin, p.tela, 0, 0.495, 0);
      // Respaldo calado, inclinado hacia atrás, con la flor tallada en el óvalo y la concha arriba.
      const respaldo = new THREE.Group();
      malla(respaldo, p.respaldo, roble);
      const flor = malla(respaldo, esfera, roble, 0, 0.315, 0);
      flor.scale.set(0.02, 0.02, 0.012);
      for (let i = 0; i < 6; i++) {
        const petalo = malla(respaldo, esfera, roble, Math.cos(i * 1.047) * 0.033, 0.315 + Math.sin(i * 1.047) * 0.042, 0);
        petalo.scale.set(0.018, 0.024, 0.008);
        petalo.rotation.z = i * 1.047 - Math.PI / 2;
      }
      for (const y of [0.245, 0.385]) pieza(respaldo, '#b47238', 0.012, 0.03, 0.012, 0, y - 0.015, 0, { roughness: 0.55 });
      for (let i = -3; i <= 3; i++) pieza(respaldo, '#a3642e', 0.012, 0.022, 0.03, i * 0.02, 0.588 - Math.abs(i) * 0.002, 0, { roughness: 0.55 });
      respaldo.position.set(0, 0.47, -0.215);
      respaldo.rotation.x = -0.13;
      grupo.add(respaldo);
    },
  },
  silla_metal: {
    nombre: 'Silla de metal', ancho: 0.42, fondo: 0.45, alto: 0.9,
    construir(grupo) {
      const gris = '#9a9c9f';
      const metal = { metalness: 0.7, roughness: 0.35 };
      for (const x of [-0.18, 0.18]) {
        cilindro(grupo, gris, 0.012, 0.45, 0.012, x, 0, 0.18, metal);
        cilindro(grupo, gris, 0.012, 0.9, 0.012, x, 0, -0.19, metal).rotation.x = -0.06;
      }
      malla(grupo, tablero(0.4, 0.4, 0.07, 0.02), material('#d49a4f', { roughness: 0.5 }), 0, 0.45, 0);
      for (let i = 0; i < 5; i++) pieza(grupo, gris, 0.36, 0.02, 0.012, 0, 0.6 + i * 0.055, -0.215 - i * 0.004, metal);
    },
  },
  mesa_comedor: {
    nombre: 'Mesa de comedor', ancho: 1.6, fondo: 0.95, alto: 0.76,
    construir(grupo) {
      const cerezo = material('#8c3f22', { roughness: 0.3 });
      malla(grupo, tablero(1.6, 0.95, 0.13, 0.03, 0.006), cerezo, 0, 0.725, 0);
      malla(grupo, tablero(1.36, 0.71, 0.08, 0.002, 0), material('#a2512a', { roughness: 0.3 }), 0, 0.7615, 0);
      malla(grupo, tablero(1.4, 0.75, 0.06, 0.08, 0), material('#7a371e', { roughness: 0.5 }), 0, 0.64, 0);
      for (const x of [-0.62, 0.62]) for (const z of [-0.3, 0.3]) {
        const pata = new THREE.Mesh(new THREE.LatheGeometry([[0.022, 0], [0.03, 0.03], [0.022, 0.08], [0.03, 0.4], [0.038, 0.55], [0.03, 0.6], [0.04, 0.64]]
          .map(([r, y]) => new THREE.Vector2(r, y)), 14), material('#7a371e', { roughness: 0.5 }));
        pata.position.set(x, 0, z);
        pata.castShadow = true;
        grupo.add(pata);
      }
      return [{ x: 0, y: 0.764, ancho: 1.6, fondo: 0.95 }];
    },
  },
  vitrina_comedor: {
    nombre: 'Mueble vitrina del comedor', ancho: 2.8, fondo: 0.5, alto: 2.15,
    construir(grupo) {
      const superficies = [];
      // Cuerpo bajo: zócalo, puertas, y encima una fila de cajones de frente curvo.
      pieza(grupo, CEREZO, 2.8, 0.08, 0.46, 0, 0, -0.02);
      const bajo = new THREE.Group();
      bajo.position.set(0, 0.08, 0);
      grupo.add(bajo);
      carcasa(bajo, CEREZO, 2.8, 0.7, 0.48, [0.5]);
      for (const x of [-0.7, 0, 0.7]) pieza(bajo, CEREZO, 0.02, 0.64, 0.46, x, 0.06, 0);
      for (let i = 0; i < 4; i++) {
        const x = -1.05 + i * 0.7;
        cajonComedor(bajo, MOLDURA, 0.68, 0.15, x, 0.535, 0.245, true);
        for (const izquierda of [true, false]) {
          const puerta = puertaLisa(MOLDURA, 0.335, 0.44, izquierda, 0.018, CEREZO);
          puerta.position.set(izquierda ? x - 0.34 : x + 0.34, 0.065, 0.25);
          bajo.add(puerta);
        }
      }
      pieza(grupo, CEREZO, 2.84, 0.03, 0.52, 0, 0.78, 0);
      // Cuerpo alto, menos hondo.
      const alto = new THREE.Group();
      alto.position.set(0, 0.81, -0.06);
      grupo.add(alto);
      const h = 1.2;
      pieza(alto, CEREZO, 2.8, h, 0.012, 0, 0, -0.184);
      for (const x of [-1.39, -0.56, 0.56, 1.39]) pieza(alto, CEREZO, 0.022, h, 0.38, x, 0, 0);
      pieza(alto, CEREZO, 2.8, 0.022, 0.38, 0, h - 0.022, 0);
      pieza(alto, CEREZO, 2.8, 0.022, 0.38, 0, 0, 0);
      // Módulos laterales: dos puertas arriba y baldas abiertas (a la derecha, una balda y un frente abatible).
      for (const lado of [-1, 1]) {
        const x = lado * 0.975;
        pieza(alto, CEREZO, 0.81, 0.02, 0.36, x, 0.74, -0.01);
        for (const izquierda of [true, false]) {
          const puerta = puertaLisa(MOLDURA, 0.4, 0.42, izquierda, 0.018, CEREZO);
          puerta.position.set(izquierda ? x - 0.405 : x + 0.405, 0.765, 0.19);
          alto.add(puerta);
        }
        if (lado < 0) {
          for (const y of [0.26, 0.5]) {
            pieza(alto, CEREZO, 0.81, 0.02, 0.36, x, y, -0.01);
            superficies.push({ x, y: 0.81 + y + 0.02, ancho: 0.8, fondo: 0.36 });
          }
          superficies.push({ x, y: 0.832, ancho: 0.8, fondo: 0.36 });
        } else {
          pieza(alto, CEREZO, 0.81, 0.02, 0.36, x, 0.42, -0.01);
          superficies.push({ x, y: 0.81 + 0.44, ancho: 0.8, fondo: 0.36 });
          const frente = new THREE.Group();
          pieza(frente, MOLDURA, 0.8, 0.39, 0.018, 0, 0, 0);
          pieza(frente, CEREZO, 0.68, 0.27, 0.008, 0, 0.06, 0.011);
          frente.position.set(x, 0.025, 0.19);
          alto.add(movil(frente, 'rotation.x', 0, 1.45));
        }
      }
      // Vitrina central: tres puertas de cristal con arcos y baldas dentro.
      for (const y of [0.3, 0.6, 0.9]) {
        pieza(alto, CEREZO, 1.1, 0.018, 0.34, 0, y, -0.02);
        superficies.push({ x: 0, y: 0.81 + y + 0.018, ancho: 1.1, fondo: 0.34 });
      }
      superficies.push({ x: 0, y: 0.832, ancho: 1.1, fondo: 0.34 });
      for (let i = 0; i < 3; i++) {
        const puerta = puertaDeCristal(MOLDURA, 0.365, h - 0.05, i !== 2);
        const hoja = puerta.children[0];
        const m = '#b27a48';
        pieza(hoja, m, 0.012, h - 0.14, 0.012, 0.1825, 0.045, 0);
        for (const y of [0.3, 0.58, 0.86]) pieza(hoja, m, 0.275, 0.012, 0.012, 0.1825, y, 0);
        for (const l of [-1, 1]) {
          const arco = pieza(hoja, m, 0.012, 0.3, 0.012, 0.1825 + l * 0.069, 0.86, 0);
          arco.rotation.z = l * 0.46;
        }
        puerta.position.set(i === 2 ? 0.55 : -0.55 + i * 0.367, 0.025, 0.19);
        alto.add(puerta);
      }
      // Cornisa con el copete curvo.
      pieza(grupo, CEREZO, 2.88, 0.06, 0.46, 0, 2.01, -0.05);
      const copete = new THREE.Shape();
      copete.moveTo(-1.44, 0);
      copete.lineTo(1.44, 0);
      copete.lineTo(1.44, 0.03);
      copete.bezierCurveTo(0.9, 0.03, 0.5, 0.085, 0, 0.085);
      copete.bezierCurveTo(-0.5, 0.085, -0.9, 0.03, -1.44, 0.03);
      const forma = new THREE.ExtrudeGeometry(copete, { depth: 0.44, bevelEnabled: false, curveSegments: 16 });
      malla(grupo, forma, material(MOLDURA), 0, 2.065, -0.27);
      return superficies;
    },
  },
  aparador_comedor: {
    nombre: 'Aparador del comedor', ancho: 2.2, fondo: 0.5, alto: 0.92,
    construir(grupo) {
      pieza(grupo, CEREZO, 2.2, 0.08, 0.46, 0, 0, -0.02);
      const cuerpo = new THREE.Group();
      cuerpo.position.y = 0.08;
      grupo.add(cuerpo);
      const superficies = carcasa(cuerpo, CEREZO, 2.2, 0.8, 0.48, [0.6]).map((s) => ({ ...s, y: s.y + 0.08 }));
      for (const x of [-0.37, 0.37]) pieza(cuerpo, CEREZO, 0.02, 0.74, 0.46, x, 0.06, 0);
      // Fila de cajones curvos arriba; debajo, puertas a los lados y cuatro cajones en el centro.
      for (const [x, ancho] of [[-0.735, 0.71], [0, 0.71], [0.735, 0.71]]) cajonComedor(cuerpo, MOLDURA, ancho, 0.16, x, 0.63, 0.245, true);
      for (const x of [-0.735, 0.735]) {
        for (const izquierda of [true, false]) {
          const puerta = puertaLisa(MOLDURA, 0.35, 0.54, izquierda, 0.018, CEREZO);
          puerta.position.set(izquierda ? x - 0.355 : x + 0.355, 0.065, 0.25);
          cuerpo.add(puerta);
        }
      }
      for (let i = 0; i < 4; i++) cajonComedor(cuerpo, CEREZO, 0.7, 0.13, 0, 0.065 + i * 0.136, 0.25, false);
      pieza(grupo, '#5c2c1a', 2.26, 0.035, 0.54, 0, 0.885, 0, { roughness: 0.4 });
      superficies.push({ x: 0, y: 0.92, ancho: 2.2, fondo: 0.5 });
      return superficies;
    },
  },
  mueble_persiana: {
    nombre: 'Mueble de persiana', ancho: 0.4, fondo: 0.4, alto: 1.25,
    construir(grupo) {
      const madera = '#8a4a2c';
      pieza(grupo, madera, 0.4, 1.05, 0.38, 0, 0, 0);
      // Remate en medio cilindro de lamas.
      const tambor = cilindro(grupo, madera, 0.19, 0.4, 0.19, 0, 0, 0);
      tambor.rotation.z = Math.PI / 2;
      tambor.position.set(0, 1.05, 0);
      for (let i = 0; i <= 10; i++) {
        const angulo = i / 10 * Math.PI;
        const lama = pieza(grupo, '#a05a36', 0.36, 0.012, 0.03, 0, 0, 0);
        lama.position.set(0, 1.05 + Math.sin(angulo) * 0.195, Math.cos(angulo) * 0.195);
        lama.rotation.x = angulo - Math.PI / 2;
      }
      for (let i = 0; i < 9; i++) pieza(grupo, '#a05a36', 0.36, 0.012, 0.012, 0, 0.12 + i * 0.1, 0.19);
    },
  },
  arcon_congelador: {
    nombre: 'Arcón congelador', ancho: 0.62, fondo: 0.56, alto: 0.86,
    construir(grupo) {
      const blanco = '#f1f0ec';
      const cuba = '#dfe4e6';
      pieza(grupo, '#2a2a2c', 0.56, 0.02, 0.5, 0, 0, 0);
      // Cuerpo hueco: paredes gruesas de aislante, cuba interior y el escalón del motor a la derecha.
      pieza(grupo, blanco, 0.62, 0.12, 0.56, 0, 0.02, 0);
      for (const z of [-0.25, 0.25]) pieza(grupo, blanco, 0.62, 0.66, 0.06, 0, 0.14, z);
      for (const x of [-0.28, 0.28]) pieza(grupo, blanco, 0.06, 0.66, 0.44, x, 0.14, 0);
      pieza(grupo, cuba, 0.5, 0.006, 0.44, 0, 0.14, 0, { roughness: 0.35 });
      for (const z of [-0.218, 0.218]) pieza(grupo, cuba, 0.5, 0.64, 0.004, 0, 0.146, z, { roughness: 0.35 });
      for (const x of [-0.248, 0.248]) pieza(grupo, cuba, 0.004, 0.64, 0.44, x, 0.146, 0, { roughness: 0.35 });
      pieza(grupo, cuba, 0.17, 0.2, 0.44, 0.165, 0.146, 0, { roughness: 0.35 });
      // Junta de goma en el borde y cesta de alambre colgada arriba.
      for (const z of [-0.25, 0.25]) pieza(grupo, '#c9c9c6', 0.6, 0.006, 0.05, 0, 0.8, z);
      for (const x of [-0.275, 0.275]) pieza(grupo, '#c9c9c6', 0.05, 0.006, 0.45, x, 0.8, 0);
      const alambre = { metalness: 0.6, roughness: 0.35 };
      for (const z of [-0.2, 0.2]) pieza(grupo, '#eef0f1', 0.22, 0.008, 0.008, -0.13, 0.77, z, alambre);
      for (const x of [-0.24, -0.02]) pieza(grupo, '#eef0f1', 0.008, 0.008, 0.408, x, 0.77, 0, alambre);
      for (let i = 0; i < 7; i++) {
        const z = -0.2 + i * 0.4 / 6;
        pieza(grupo, '#eef0f1', 0.006, 0.15, 0.006, -0.24, 0.62, z, alambre);
        pieza(grupo, '#eef0f1', 0.006, 0.15, 0.006, -0.02, 0.62, z, alambre);
        pieza(grupo, '#eef0f1', 0.22, 0.006, 0.006, -0.13, 0.62, z, alambre);
      }
      const tapa = new THREE.Group();
      blando(tapa, '#f6f5f1', 0.63, 0.06, 0.57, 0, 0, 0.285, 0.02);
      pieza(tapa, cuba, 0.5, 0.012, 0.44, 0, -0.01, 0.285, { roughness: 0.35 });
      pieza(tapa, '#d8d6d0', 0.14, 0.02, 0.02, 0, 0.01, 0.58);
      tapa.position.set(0, 0.8, -0.285);
      grupo.add(movil(tapa, 'rotation.x', 0, -1.2));
      return [{ x: 0, y: 0.86, ancho: 0.62, fondo: 0.56 }, { x: -0.04, y: 0.146, ancho: 0.32, fondo: 0.43 }];
    },
  },
  tendedero_pared: {
    nombre: 'Tendedero de pared', ancho: 1.0, fondo: 0.5, alto: 0.1, apoyado: true,
    construir(grupo) {
      const gris = '#b4b6b8';
      const metal = { metalness: 0.6, roughness: 0.4 };
      for (const x of [-0.48, 0.48]) {
        pieza(grupo, gris, 0.02, 0.1, 0.02, x, 0, -0.24, metal);
        for (let i = 0; i < 4; i++) {
          const aspa = pieza(grupo, gris, 0.012, 0.012, 0.16, x, 0.045, -0.18 + i * 0.12, metal);
          aspa.rotation.x = i % 2 ? 0.5 : -0.5;
        }
      }
      for (let i = 0; i < 5; i++) pieza(grupo, '#3d4a8a', 0.98, 0.008, 0.008, 0, 0.08, -0.16 + i * 0.1);
    },
  },
  armario_patio: {
    nombre: 'Armario del patio', ancho: 1.0, fondo: 0.5, alto: 1.95,
    construir(grupo) {
      const blanco = '#ece6d6';
      const superficies = carcasa(grupo, blanco, 1.0, 1.9, 0.48, [0.45, 0.85, 1.25], 0, 0.03);
      pieza(grupo, blanco, 1.04, 0.05, 0.52, 0, 1.9, 0);
      // Baldas de obra con cenefa de azulejo.
      for (const y of [0.45, 0.85, 1.25]) pieza(grupo, '#3a4466', 0.94, 0.03, 0.006, 0, y, 0.23);
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(blanco, 0.49, 1.8, izquierda, 0.03);
        const hoja = puerta.children[0];
        const l = izquierda ? 1 : -1;
        const z = l * 0.017;
        // Cuarterón abajo y celosía de rombos arriba.
        pieza(hoja, '#e2dccb', 0.35, 0.62, 0.008, 0.245, 0.12, z);
        pieza(hoja, '#e2dccb', 0.35, 0.3, 0.008, 0.245, 0.8, z);
        const celosia = new THREE.Mesh(cubo, rejilla('#f3eee0', 5, 6));
        celosia.material.emissiveIntensity = 0;
        celosia.scale.set(0.35, 0.5, 0.004);
        celosia.position.set(0.245, 1.4, z * 1.1);
        hoja.add(celosia);
        pieza(hoja, '#3b3a36', 0.33, 0.48, 0.002, 0.245, 1.16, z * 0.95);
        puerta.position.set(izquierda ? -0.495 : 0.495, 0.06, 0.255);
        grupo.add(puerta);
      }
      return superficies;
    },
  },
  pila_lavadero: {
    nombre: 'Pila de lavar', ancho: 0.6, fondo: 0.5, alto: 0.85,
    construir(grupo) {
      const piedra = '#c9c2b2';
      const gris = '#8c8f92';
      for (const x of [-0.26, 0.26]) for (const z of [-0.2, 0.2]) pieza(grupo, gris, 0.03, 0.55, 0.03, x, 0, z, { metalness: 0.5, roughness: 0.5 });
      for (const z of [-0.2, 0.2]) pieza(grupo, gris, 0.55, 0.03, 0.03, 0, 0.52, z, { metalness: 0.5, roughness: 0.5 });
      // Pila de piedra con la tabla de lavar inclinada.
      pieza(grupo, piedra, 0.6, 0.04, 0.5, 0, 0.55, 0);
      for (const x of [-0.28, 0.28]) pieza(grupo, piedra, 0.04, 0.28, 0.5, x, 0.57, 0);
      pieza(grupo, piedra, 0.6, 0.28, 0.04, 0, 0.57, -0.23);
      pieza(grupo, piedra, 0.6, 0.2, 0.04, 0, 0.57, 0.23);
      const tabla = pieza(grupo, '#bdb6a6', 0.52, 0.02, 0.42, 0, 0.66, 0.02);
      tabla.rotation.x = 0.35;
      for (let i = 0; i < 6; i++) {
        const estria = pieza(grupo, '#a9a292', 0.46, 0.012, 0.012, 0, 0.745 - i * 0.022, -0.13 + i * 0.06);
        estria.rotation.x = 0.35;
      }
    },
  },
  armario_resina: {
    nombre: 'Armario de resina', ancho: 0.7, fondo: 0.4, alto: 0.92,
    construir(grupo) {
      const gris = '#d9d6cc';
      const superficies = carcasa(grupo, gris, 0.7, 0.9, 0.38, [0.45]);
      pieza(grupo, '#c9c6bc', 0.72, 0.025, 0.42, 0, 0.895, 0);
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa('#e9e6dd', 0.345, 0.76, izquierda, 0.02);
        puerta.position.set(izquierda ? -0.348 : 0.348, 0.07, 0.2);
        grupo.add(puerta);
      }
      pieza(grupo, '#d9603a', 0.5, 0.03, 0.012, 0, 0.845, 0.2);
      superficies.push({ x: 0, y: 0.92, ancho: 0.7, fondo: 0.4 });
      return superficies;
    },
  },
  calentador: {
    nombre: 'Calentador de gas', ancho: 0.36, fondo: 0.24, alto: 1.4, apoyado: true,
    construir(grupo) {
      const laton = material('#c2a14a', { metalness: 0.75, roughness: 0.35 });
      blando(grupo, '#f3f2ee', 0.36, 0.62, 0.22, 0, 0, 0, 0.02);
      // Placa del frente con mirilla y dos mandos giratorios.
      rb(grupo, material('#d9a25a', { roughness: 0.5 }), 0.2, 0.08, 0.004, 0, 0.08, 0.111, 0.006);
      pieza(grupo, '#101214', 0.05, 0.02, 0.003, 0, 0.125, 0.1125, { roughness: 0.15 });
      for (const x of [-0.05, 0.05]) {
        rosca(grupo, material('#cfcfcf', { metalness: 0.5, roughness: 0.4 }), 0.016, 0.012, x, 0.108, 0.118, 'z', 28);
        rb(grupo, plasticoNegro(), 0.003, 0.016, 0.003, x, 0.106, 0.124, 0.001);
      }
      // Salida de humos con collarines y tuberías con sus tuercas.
      cilindro(grupo, '#ecebe6', 0.055, 0.75, 0.055, 0, 0.62, 0);
      for (const y of [0.635, 1.0]) rosca(grupo, material('#d5d3cc', { metalness: 0.3, roughness: 0.5 }), 0.06, 0.02, 0, y, 0, 'y', 32);
      for (const x of [-0.1, 0.1]) {
        cilindro(grupo, '#3c8a55', 0.012, 0.5, 0.012, x, -0.5, -0.05);
        rosca(grupo, laton, 0.018, 0.022, x, -0.012, -0.05, 'y', 6);
      }
    },
  },
  lavadora_superior: {
    nombre: 'Lavadora de carga superior', ancho: 0.4, fondo: 0.6, alto: 0.9,
    construir(grupo) {
      blando(grupo, '#f4f3ef', 0.4, 0.84, 0.6, 0, 0.02, 0, 0.02);
      pieza(grupo, '#2a2a2c', 0.36, 0.02, 0.56, 0, 0, 0);
      pieza(grupo, '#e4e3df', 0.4, 0.05, 0.1, 0, 0.86, -0.25);
      pieza(grupo, '#3a3d42', 0.3, 0.02, 0.36, 0, 0.845, 0.04, { metalness: 0.6, roughness: 0.3 });
      const tapa = new THREE.Group();
      blando(tapa, '#f8f7f3', 0.38, 0.04, 0.46, 0, 0, 0.23, 0.015);
      tapa.position.set(0, 0.86, -0.2);
      grupo.add(movil(tapa, 'rotation.x', 0, -1.35));
    },
  },
  bombona: {
    nombre: 'Bombona de gas', ancho: 0.3, fondo: 0.3, alto: 0.62,
    construir(grupo) {
      const gris = '#9a9da0';
      const chapa = material(gris, { metalness: 0.45, roughness: 0.45 });
      const laton = material('#c2a14a', { metalness: 0.75, roughness: 0.35 });
      cilindro(grupo, '#6f7275', 0.13, 0.03, 0.13, 0, 0, 0);
      rosca(grupo, chapa, 0.15, 0.4, 0, 0.23, 0, 'y', 40);
      const hombro = new THREE.Mesh(esfera, chapa);
      hombro.scale.set(0.15, 0.09, 0.15);
      hombro.position.y = 0.43;
      grupo.add(hombro);
      // Cordones de soldadura, aro protector, válvula, regulador y goma naranja.
      for (const y of [0.05, 0.23, 0.42]) rosca(grupo, material('#85888b', { metalness: 0.4, roughness: 0.55 }), 0.152, 0.008, 0, y, 0, 'y', 40);
      aro(grupo, '#7d8083', 0.1, 0.08, 0.5);
      rosca(grupo, laton, 0.022, 0.014, 0, 0.507, 0);
      rosca(grupo, laton, 0.013, 0.05, 0, 0.535, 0);
      rosca(grupo, material('#c9ccd0', { metalness: 0.7, roughness: 0.35 }), 0.034, 0.022, 0, 0.568, 0);
      rb(grupo, plasticoNegro(), 0.034, 0.012, 0.012, 0, 0.579, 0, 0.004);
      rosca(grupo, laton, 0.008, 0.03, 0.045, 0.568, 0, 'x');
      cable(grupo, [[0.058, 0.568, 0], [0.12, 0.56, 0.01], [0.155, 0.46, 0.03], [0.158, 0.2, 0.04], [0.15, 0.02, 0.05]], 0.0065, material('#e06a1a', { roughness: 0.6 }));
    },
  },
  cubo_fregona: {
    nombre: 'Cubo de fregar', ancho: 0.4, fondo: 0.28, alto: 0.3,
    construir(grupo) {
      blando(grupo, '#b9bbb8', 0.4, 0.26, 0.28, 0, 0, 0, 0.04);
      rb(grupo, material('#a9aba8', { roughness: 0.7 }), 0.41, 0.018, 0.29, 0, 0.243, 0, 0.008);
      pieza(grupo, '#5d6a70', 0.34, 0.004, 0.22, 0, 0.257, 0, { roughness: 0.1 });
      // Escurridor ranurado y asa de alambre caída sobre el frente.
      blando(grupo, '#eeeeea', 0.2, 0.1, 0.22, 0.08, 0.2, 0, 0.03);
      for (let i = 0; i < 6; i++) rb(grupo, material('#8f918d', { roughness: 0.8 }), 0.012, 0.002, 0.15, 0.015 + i * 0.026, 0.2995, 0, 0.0005);
      curvo(grupo, [[-0.203, 0.235, 0], [-0.2, 0.18, 0.1], [-0.1, 0.15, 0.148], [0.1, 0.15, 0.148], [0.2, 0.18, 0.1], [0.203, 0.235, 0]], 0.0035, material('#c5c7c9', { metalness: 0.8, roughness: 0.3 }));
      for (const x of [-0.203, 0.203]) rosca(grupo, material('#8f918d', { roughness: 0.6 }), 0.012, 0.008, x, 0.235, 0, 'x');
    },
  },
  bajante: {
    nombre: 'Bajante', ancho: 0.16, fondo: 0.16, alto: 3.1,
    construir(grupo) {
      cilindro(grupo, '#e9e1cc', 0.065, 3.1, 0.065, 0, 0, 0);
      for (const y of [0.9, 2.1]) cilindro(grupo, '#d8cfb8', 0.075, 0.06, 0.075, 0, y, 0);
    },
  },
  cubo_basura: {
    nombre: 'Cubo de pienso', ancho: 0.32, fondo: 0.4, alto: 0.62,
    construir(grupo) {
      // Cubo de plástico translúcido con el pienso del gato dentro y tapa negra abatible.
      const plastico = { transparent: true, opacity: 0.45, roughness: 0.25 };
      const pienso = material('#9a6233', { roughness: 0.95 });
      pieza(grupo, '#8f9092', 0.28, 0.02, 0.36, 0, 0, 0);
      for (const z of [-0.185, 0.185]) pieza(grupo, '#a9abad', 0.3, 0.55, 0.01, 0, 0, z, plastico);
      for (const x of [-0.145, 0.145]) pieza(grupo, '#a9abad', 0.01, 0.55, 0.36, x, 0, 0, plastico);
      pieza(grupo, '#9a6233', 0.275, 0.33, 0.355, 0, 0.02, 0, { roughness: 0.95 });
      let semilla = 7;
      const azar = () => (semilla = (semilla * 16807) % 2147483647) / 2147483647;
      for (let i = 0; i < 90; i++) {
        const grano = new THREE.Mesh(esfera, i % 3 ? pienso : material('#b5763c', { roughness: 0.95 }));
        grano.scale.set(0.014, 0.009, 0.014);
        grano.position.set((azar() - 0.5) * 0.25, 0.352 + azar() * 0.012, (azar() - 0.5) * 0.33);
        grupo.add(grano);
      }
      // Cazo para servir, medio hundido en el pienso.
      const cazo = cilindro(grupo, '#3f7fb5', 0.04, 0.05, 0.04, 0.05, 0.35, 0.06);
      cazo.rotation.z = 0.5;
      pieza(grupo, '#3f7fb5', 0.09, 0.012, 0.02, 0.11, 0.4, 0.06).rotation.z = 0.5;
      pieza(grupo, '#2a2a2c', 0.31, 0.012, 0.39, 0, 0.545, 0);
      pieza(grupo, '#8f9092', 0.29, 0.011, 0.37, 0, 0.5455, 0, plastico);
      const tapa = new THREE.Group();
      blando(tapa, '#1c1c1e', 0.32, 0.06, 0.4, 0, 0, 0.2, 0.025);
      pieza(tapa, '#2c2c2f', 0.1, 0.02, 0.03, 0, 0.01, 0.405);
      tapa.position.set(0, 0.555, -0.2);
      grupo.add(movil(tapa, 'rotation.x', 0, -1.25));
      return [{ x: 0, y: 0.62, ancho: 0.32, fondo: 0.4 }];
    },
  },
  dispensador_agua: {
    nombre: 'Dispensador de agua', ancho: 0.34, fondo: 0.34, alto: 1.5,
    construir(grupo) {
      const turquesa = '#4fb7b3';
      const agua = material('#9cc4e6', { transparent: true, opacity: 0.55, roughness: 0.15 });
      // Taburete turquesa, cuerpo blanco con frente plateado y garrafa encima.
      pieza(grupo, turquesa, 0.34, 0.03, 0.34, 0, 0.17, 0);
      for (const x of [-0.14, 0.14]) for (const z of [-0.14, 0.14]) pieza(grupo, turquesa, 0.05, 0.17, 0.05, x, 0, z);
      blando(grupo, '#f1f0ec', 0.3, 0.88, 0.3, 0, 0.2, 0, 0.03);
      pieza(grupo, '#b9bcc0', 0.2, 0.5, 0.01, 0, 0.56, 0.15, { metalness: 0.6, roughness: 0.35 });
      // Hueco de servir con bandeja ranurada, dos grifos y sus pilotos.
      pieza(grupo, '#2a2c2f', 0.18, 0.17, 0.004, 0, 0.62, 0.1555, { roughness: 0.6 });
      rb(grupo, material('#dcdcd8', { roughness: 0.6 }), 0.22, 0.02, 0.07, 0, 0.6, 0.175, 0.006);
      for (let i = 0; i < 7; i++) rb(grupo, material('#6f7174', { roughness: 0.7 }), 0.004, 0.001, 0.05, -0.075 + i * 0.025, 0.6198, 0.178, 0.0003);
      [['#c8382f', -0.045], ['#2f62c8', 0.045]].forEach(([color, x]) => {
        rb(grupo, material(color, { roughness: 0.45 }), 0.034, 0.035, 0.04, x, 0.78, 0.165, 0.006);
        rosca(grupo, material('#e9e9e5', { roughness: 0.5 }), 0.009, 0.03, x, 0.768, 0.172);
        rosca(grupo, luzPropia(color), 0.004, 0.002, x, 0.86, 0.1556, 'z', 12);
      });
      // Garrafa con cuello, hombro, nervios y nivel de agua.
      cilindro(grupo, '#9cc4e6', 0.06, 0.06, 0.06, 0, 1.08, 0, { transparent: true, opacity: 0.6, roughness: 0.2 });
      rosca(grupo, agua, 0.135, 0.3, 0, 1.29, 0, 'y', 36);
      const hombro = bola(grupo, 0.135, 0, 1.14, 0, agua);
      hombro.scale.y = 0.4;
      const fondo = bola(grupo, 0.135, 0, 1.44, 0, agua);
      fondo.scale.y = 0.25;
      for (const y of [1.22, 1.29, 1.36]) rosca(grupo, agua, 0.138, 0.012, 0, y, 0, 'y', 36);
      rosca(grupo, material('#6fa9d8', { transparent: true, opacity: 0.5, roughness: 0.1 }), 0.128, 0.2, 0, 1.24, 0, 'y', 36);
    },
  },
  mesita_redonda: {
    nombre: 'Mesita redonda', ancho: 0.46, fondo: 0.46, alto: 0.72,
    construir(grupo) {
      const cerezo = '#6e3823';
      cilindro(grupo, cerezo, 0.2, 0.66, 0.2, 0, 0.03, 0).material = veteado('#8a4a2c', 0.5, true);
      cilindro(grupo, '#5c2d1c', 0.21, 0.03, 0.21, 0, 0, 0);
      cilindro(grupo, cerezo, 0.23, 0.03, 0.23, 0, 0.69, 0).material = veteado('#8a4a2c', 0.45);
      for (let i = 0; i < 4; i++) {
        const cajon = new THREE.Group();
        pieza(cajon, '#7d4229', 0.2, 0.12, 0.02, 0, 0, 0).material = veteado('#9a5634', 0.5);
        pieza(cajon, cerezo, 0.18, 0.1, 0.16, 0, 0.01, -0.09);
        pieza(cajon, '#b89a4a', 0.03, 0.02, 0.015, 0, 0.05, 0.016, { metalness: 0.6, roughness: 0.4 });
        cajon.position.set(0, 0.08 + i * 0.145, 0.195);
        grupo.add(movil(cajon, 'position.z', 0.195, 0.32));
      }
      return [{ x: 0, y: 0.72, ancho: 0.4, fondo: 0.4 }];
    },
  },
  espejo_alto: {
    nombre: 'Espejo de pared', ancho: 0.72, fondo: 0.06, alto: 1.05, apoyado: true,
    construir(grupo) {
      blando(grupo, '#6a2f22', 0.72, 1.05, 0.035, 0, 0, 0, 0.017);
      pieza(grupo, '#bcd3d8', 0.58, 0.9, 0.008, 0, 0.075, 0.018, { roughness: 0.08, metalness: 0.6 });
    },
  },
  banco_zapatero: {
    nombre: 'Banco zapatero', ancho: 0.6, fondo: 0.35, alto: 0.5,
    construir(grupo) {
      const superficies = carcasa(grupo, '#5a3a22', 0.6, 0.42, 0.33, [0.22]);
      mullido(grupo, '#55534f', 0.6, 0.08, 0.35, 0, 0.42, 0, 0.03);
      return superficies;
    },
  },
  perchero: {
    nombre: 'Perchero con baldas', ancho: 0.45, fondo: 0.35, alto: 1.75,
    construir(grupo) {
      const blanco = '#eeeeea';
      const superficies = [];
      for (const x of [-0.21, 0.21]) for (const z of [-0.16, 0.16]) pieza(grupo, blanco, 0.022, 1.75, 0.022, x, 0, z);
      for (const y of [0.08, 0.42, 0.78, 1.5]) {
        pieza(grupo, '#d8b98a', 0.42, 0.02, 0.33, 0, y, 0);
        superficies.push({ x: 0, y: y + 0.02, ancho: 0.42, fondo: 0.33 });
      }
      pieza(grupo, blanco, 0.42, 0.022, 0.022, 0, 1.3, 0.16);
      for (const x of [-0.14, 0, 0.14]) pieza(grupo, blanco, 0.015, 0.05, 0.04, x, 1.26, 0.185);
      return superficies;
    },
  },
  sillon_clasico: {
    nombre: 'Sillón clásico', ancho: 0.7, fondo: 0.8, alto: 1.02,
    construir(grupo) {
      // Bastidor del asiento, patas curvas y cojín.
      const bastidor = blando(grupo, '#6b3620', 0.6, 0.075, 0.6, 0, 0.255, 0.03, 0.03);
      bastidor.material = NOGAL;
      for (const l of [-1, 1]) {
        pataClasica(grupo, l * 0.27, 0.3, 0.29, l, false);
        pataClasica(grupo, l * 0.26, -0.22, 0.29, l, true);
      }
      const cojin = mullido(grupo, 'flores', 0.53, 0.12, 0.54, 0, 0.31, 0.04, 0.055);
      cojin.rotation.x = -0.03;
      // Respaldo inclinado: marco de madera con copete curvo y acolchado de flores.
      const respaldo = new THREE.Group();
      recorte(respaldo, formaRespaldo(0.29, 0.69, 0.5), 0.028, 0.012, NOGAL, -0.04);
      recorte(respaldo, formaRespaldo(0.245, 0.645, 0.47, 0.06), 0.02, 0.03, tapizadoFlores(), 0.0, 0.03);
      respaldo.position.set(0, 0.31, -0.21);
      respaldo.rotation.x = -0.2;
      grupo.add(respaldo);
      // Brazos: salen del respaldo, bajan en curva y acaban en voluta; arriba llevan su almohadilla.
      for (const l of [-1, 1]) {
        const x = l * 0.315;
        curvo(grupo, [[l * 0.285, 0.66, -0.28], [x, 0.635, -0.1], [x, 0.62, 0.14], [x, 0.6, 0.27], [x, 0.54, 0.325],
          [x, 0.45, 0.31], [l * 0.3, 0.36, 0.27], [l * 0.29, 0.3, 0.27]], 0.025);
        const voluta = sombra(new THREE.Mesh(new THREE.CylinderGeometry(0.036, 0.036, 0.06, 18), NOGAL), grupo);
        voluta.rotation.z = Math.PI / 2;
        voluta.position.set(x, 0.575, 0.305);
        const almohadilla = mullido(grupo, 'flores', 0.065, 0.035, 0.27, x, 0.635, 0.0, 0.017);
        almohadilla.rotation.x = 0.07;
      }
      return [{ x: 0, y: 0.43, ancho: 0.5, fondo: 0.5 }];
    },
  },
  sofa_clasico: {
    nombre: 'Sofá clásico', ancho: 1.9, fondo: 0.8, alto: 0.95,
    construir(grupo) {
      const bastidor = blando(grupo, '#6b3620', 1.84, 0.08, 0.64, 0, 0.19, 0.03, 0.03);
      bastidor.material = NOGAL;
      for (const x of [-0.86, -0.29, 0.29, 0.86]) {
        pataClasica(grupo, x, 0.31, 0.22, Math.sign(x), false);
        pataClasica(grupo, x, -0.24, 0.22, Math.sign(x), true);
      }
      for (const x of [-0.54, 0, 0.54]) mullido(grupo, 'flores', 0.535, 0.13, 0.58, x, 0.255, 0.05, 0.055);
      // Respaldo corrido con el copete más alto en el centro.
      const respaldo = new THREE.Group();
      recorte(respaldo, formaRespaldo(0.88, 0.6, 0.42), 0.03, 0.012, NOGAL, -0.04);
      recorte(respaldo, formaRespaldo(0.83, 0.55, 0.39, 0.05), 0.02, 0.035, tapizadoFlores(), 0.0, 0.035);
      respaldo.position.set(0, 0.27, -0.24);
      respaldo.rotation.x = -0.17;
      grupo.add(respaldo);
      // Brazos enrollados hacia fuera, con la voluta de madera por delante.
      for (const l of [-1, 1]) {
        const x = l * 0.86;
        mullido(grupo, 'flores', 0.1, 0.25, 0.6, x - l * 0.02, 0.26, 0.04, 0.04);
        const rollo = sombra(new THREE.Mesh(telaUniforme(new THREE.CylinderGeometry(0.075, 0.075, 0.6, 20)), tapizadoFlores()), grupo);
        rollo.rotation.x = Math.PI / 2;
        rollo.position.set(x, 0.53, 0.04);
        const voluta = sombra(new THREE.Mesh(new THREE.CylinderGeometry(0.082, 0.082, 0.025, 22), NOGAL), grupo);
        voluta.rotation.x = Math.PI / 2;
        voluta.position.set(x, 0.53, 0.35);
        curvo(grupo, [[x, 0.46, 0.35], [x - l * 0.03, 0.36, 0.345], [x - l * 0.01, 0.24, 0.34]], 0.024);
      }
      return [{ x: 0, y: 0.385, ancho: 1.6, fondo: 0.55 }];
    },
  },
  cajonera: {
    nombre: 'Cajonera blanca', ancho: 0.36, fondo: 0.5, alto: 0.7,
    construir(grupo) {
      const blanco = '#f1f0ec';
      pieza(grupo, blanco, 0.36, 0.7, 0.46, 0, 0, -0.02);
      for (let i = 0; i < 5; i++) {
        const cajon = new THREE.Group();
        pieza(cajon, '#fafaf7', 0.34, 0.125, 0.018, 0, 0, 0);
        pieza(cajon, '#d5d4cf', 0.12, 0.015, 0.006, 0, 0.1, 0.01);
        cajon.position.set(0, 0.02 + i * 0.135, 0.22);
        grupo.add(movil(cajon, 'position.z', 0.22, 0.42));
      }
      return [{ x: 0, y: 0.7, ancho: 0.36, fondo: 0.5 }];
    },
  },
  armario_bano: {
    nombre: 'Armario empotrado', ancho: 1.5, fondo: 0.9, alto: 2.1,
    construir(grupo) {
      const pino = '#a8572b';
      const claro = '#b9652f';
      const superficies = carcasa(grupo, pino, 1.5, 2.1, 0.86, [0.62, 1.0, 1.38, 1.74]);
      pieza(grupo, pino, 0.04, 2.02, 0.02, 0, 0.06, 0.43);
      for (const x of [-0.37, 0.37]) {
        for (let fila = 0; fila < 3; fila++) {
          const cajon = new THREE.Group();
          pieza(cajon, claro, 0.7, 0.18, 0.02, 0, 0, 0.27);
          pieza(cajon, pino, 0.66, 0.012, 0.5, 0, 0.02, 0);
          for (const lado of [-0.33, 0.33]) pieza(cajon, pino, 0.012, 0.12, 0.5, lado, 0.02, 0);
          for (const tirador of [-0.2, 0.2]) pieza(cajon, '#b89a4a', 0.07, 0.02, 0.015, tirador, 0.08, 0.285, { metalness: 0.6, roughness: 0.4 });
          cajon.position.set(x, 0.065 + fila * 0.19, 0.162);
          grupo.add(movil(cajon, 'position.z', 0.162, 0.51));
        }
      }
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(pino, 0.72, 1.44, izquierda, 0.022, claro);
        puerta.position.set(izquierda ? -0.74 : 0.74, 0.645, 0.442);
        grupo.add(puerta);
      }
      return superficies;
    },
  },
  altillo: {
    nombre: 'Altillo', ancho: 1.5, fondo: 0.9, alto: 0.75, apoyado: true,
    construir: (grupo) => altillo(grupo, 1.5, 0.75, 0.86, 0, 0, 0),
  },
  ducha: {
    nombre: 'Ducha', ancho: 1.7, fondo: 0.9, alto: 3.1,
    construir(grupo) {
      const azulejo = '#cdbb9c';
      // De obra: el plato va de la pared al pilar que hay junto a la puerta, sin macizo a la izquierda.
      pieza(grupo, azulejo, 0.2, 3.1, 0.9, 0.75, 0, 0);
      pieza(grupo, '#c2ae8c', 1.5, 0.1, 0.9, -0.1, 0, 0);
      pieza(grupo, azulejo, 1.5, 0.35, 0.9, -0.1, 2.0, 0);
      pieza(grupo, '#7a3a26', 1.5, 0.04, 0.03, -0.1, 1.96, 0.44);
      // Altillo idéntico al del armario de enfrente, de pared a pilar y hasta el fondo.
      altillo(grupo, 1.5, 0.75, 0.86, -0.1, 2.35, 0.008);
      // Grifería pegada a la pared del fondo; el hueco queda abierto, sin cortina ni mampara.
      const metal = { metalness: 0.7, roughness: 0.3 };
      pieza(grupo, '#c9c9c6', 0.02, 0.8, 0.02, -0.08, 1.05, -0.425, metal);
      pieza(grupo, '#c9c9c6', 0.02, 0.02, 0.1, -0.08, 1.83, -0.38, metal);
      pieza(grupo, '#eeeeea', 0.16, 0.03, 0.09, -0.08, 1.8, -0.33);
      pieza(grupo, '#c9c9c6', 0.14, 0.05, 0.06, -0.08, 1.02, -0.41, metal);
    },
  },
  inodoro: {
    nombre: 'Inodoro', ancho: 0.4, fondo: 0.68, alto: 0.78,
    construir(grupo) {
      const loza = '#f4f3ef';
      const brillo = { roughness: 0.25 };
      blando(grupo, loza, 0.24, 0.36, 0.42, 0, 0, 0.02, 0.07);
      cilindro(grupo, loza, 0.19, 0.1, 0.25, 0, 0.32, 0.08, brillo);
      cilindro(grupo, '#fbfbf9', 0.2, 0.025, 0.26, 0, 0.42, 0.08, brillo);
      blando(grupo, loza, 0.38, 0.36, 0.18, 0, 0.4, -0.25, 0.04);
      pieza(grupo, loza, 0.4, 0.03, 0.2, 0, 0.76, -0.25);
    },
  },
  bide: {
    nombre: 'Bidé', ancho: 0.38, fondo: 0.58, alto: 0.42,
    construir(grupo) {
      const loza = '#f4f3ef';
      blando(grupo, loza, 0.24, 0.3, 0.4, 0, 0, -0.04, 0.07);
      cilindro(grupo, loza, 0.19, 0.12, 0.27, 0, 0.27, 0.0, { roughness: 0.25 });
      cilindro(grupo, '#dcdcd6', 0.14, 0.01, 0.2, 0, 0.385, 0.02, { roughness: 0.2 });
      pieza(grupo, '#c9c9c6', 0.04, 0.09, 0.04, 0, 0.39, -0.22, { metalness: 0.7, roughness: 0.3 });
    },
  },
  lavabo_doble: {
    nombre: 'Lavabo doble', ancho: 1.3, fondo: 0.56, alto: 0.86,
    construir(grupo) {
      const caoba = '#5a2e1c';
      const superficies = carcasa(grupo, caoba, 1.2, 0.8, 0.5, [0.4]);
      pieza(grupo, caoba, 0.03, 0.74, 0.5, 0, 0.06, 0);
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(caoba, 0.59, 0.72, izquierda, 0.02, '#6b3823');
        puerta.position.set(izquierda ? -0.595 : 0.595, 0.06, 0.262);
        grupo.add(puerta);
      }
      blando(grupo, '#cfc2b0', 1.3, 0.06, 0.56, 0, 0.8, 0.02, 0.025);
      const metal = { metalness: 0.7, roughness: 0.3 };
      for (const x of [-0.32, 0.32]) {
        cilindro(grupo, '#d9903f', 0.22, 0.02, 0.16, x, 0.85, 0.06, { roughness: 0.3 });
        cilindro(grupo, '#b87428', 0.17, 0.004, 0.115, x, 0.868, 0.06, { roughness: 0.3 });
        pieza(grupo, '#c9c9c6', 0.035, 0.1, 0.035, x, 0.86, -0.17, metal);
        pieza(grupo, '#c9c9c6', 0.025, 0.02, 0.1, x, 0.94, -0.13, metal);
      }
      superficies.push({ x: 0, y: 0.86, ancho: 1.3, fondo: 0.56 });
      return superficies;
    },
  },
  espejo: {
    nombre: 'Espejo', ancho: 1.05, fondo: 0.06, alto: 0.8, apoyado: true,
    construir(grupo) {
      const caoba = '#6a2f22';
      pieza(grupo, caoba, 1.05, 0.8, 0.03, 0, 0, 0);
      pieza(grupo, '#bcd3d8', 0.9, 0.65, 0.008, 0, 0.075, 0.016, { roughness: 0.08, metalness: 0.6 });
    },
  },
  sofa_chaise: {
    nombre: 'Sofá con chaise longue', ancho: 2.0, fondo: 0.95, alto: 0.9,
    construir(grupo) {
      const gris = '#77706a';
      const oscuro = '#5d5752';
      for (const x of [-0.9, 0, 0.9]) for (const z of [-0.38, 0.38]) cilindro(grupo, '#262321', 0.025, 0.05, 0.025, x, 0, z);
      for (const x of [0.28, 0.92]) cilindro(grupo, '#262321', 0.025, 0.05, 0.025, x, 0, 1.0);
      // Cuerpo, brazos redondeados y respaldo.
      mullido(grupo, oscuro, 1.98, 0.24, 0.9, 0, 0.05, 0, 0.06);
      mullido(grupo, oscuro, 1.98, 0.56, 0.14, 0, 0.24, -0.395, 0.06);
      for (const x of [-0.93, 0.93]) mullido(grupo, oscuro, 0.12, 0.38, 0.9, x, 0.22, 0, 0.055);
      // Asientos: tres cojines con su costura, algo hundidos hacia el respaldo.
      for (const x of [-0.578, 0, 0.578]) {
        const asiento = mullido(grupo, gris, 0.57, 0.18, 0.7, x, 0.27, 0.085, 0.075);
        asiento.rotation.x = -0.03;
      }
      // Respaldos mullidos, cada uno un poco distinto.
      [-0.578, 0, 0.578].forEach((x, i) => {
        const cojin = mullido(grupo, gris, 0.565, 0.44, 0.24, x, 0.42, -0.255, 0.11);
        cojin.rotation.x = -0.2;
        cojin.rotation.z = [0.02, -0.015, 0.01][i];
      });
      // Chaise longue: arcón que sobresale por el lado derecho, con su colchoneta.
      mullido(grupo, oscuro, 0.8, 0.27, 0.64, 0.59, 0.05, 0.77, 0.06);
      const colchoneta = mullido(grupo, gris, 0.76, 0.17, 0.62, 0.59, 0.28, 0.76, 0.075);
      colchoneta.rotation.x = 0.02;
      return [{ x: 0, y: 0.45, ancho: 1.7, fondo: 0.7 }];
    },
  },
  sillon: {
    nombre: 'Sillón', ancho: 0.75, fondo: 0.72, alto: 0.8,
    construir(grupo) {
      const tela = '#4a4346';
      const cojines = '#5a5255';
      for (const x of [-0.3, 0.3]) for (const z of [-0.28, 0.28]) cilindro(grupo, '#1d1a1a', 0.025, 0.05, 0.025, x, 0, z);
      mullido(grupo, tela, 0.74, 0.25, 0.68, 0, 0.05, 0, 0.06);
      mullido(grupo, tela, 0.74, 0.58, 0.15, 0, 0.2, -0.275, 0.065);
      for (const x of [-0.305, 0.305]) mullido(grupo, tela, 0.13, 0.36, 0.66, x, 0.22, 0.01, 0.06);
      const asiento = mullido(grupo, cojines, 0.48, 0.17, 0.52, 0, 0.27, 0.075, 0.07);
      asiento.rotation.x = -0.03;
      const cojin = mullido(grupo, cojines, 0.475, 0.4, 0.2, 0, 0.4, -0.15, 0.09);
      cojin.rotation.x = -0.2;
      return [{ x: 0, y: 0.44, ancho: 0.48, fondo: 0.5 }];
    },
  },
  mesa_centro: {
    nombre: 'Mesa de centro', ancho: 1.0, fondo: 0.6, alto: 0.45,
    construir(grupo) {
      const cerezo = '#5c2622';
      for (const z of [-0.265, 0.265]) pieza(grupo, cerezo, 1.0, 0.05, 0.07, 0, 0.4, z);
      for (const x of [-0.465, 0.465]) pieza(grupo, cerezo, 0.07, 0.05, 0.46, x, 0.4, 0);
      pieza(grupo, '#3b3a3c', 0.86, 0.01, 0.46, 0, 0.43, 0, { transparent: true, opacity: 0.45, roughness: 0.1 });
      for (const x of [-0.43, 0.43]) for (const z of [-0.24, 0.24]) pieza(grupo, cerezo, 0.06, 0.4, 0.06, x, 0, z);
      pieza(grupo, cerezo, 0.84, 0.025, 0.46, 0, 0.1, 0);
      return [{ x: 0, y: 0.45, ancho: 1.0, fondo: 0.6 }, { x: 0, y: 0.125, ancho: 0.84, fondo: 0.46 }];
    },
  },
  mueble_tv: {
    nombre: 'Mueble de la tele', ancho: 1.45, fondo: 0.42, alto: 0.4,
    construir(grupo) {
      const blanco = '#f1f0ec';
      pieza(grupo, blanco, 1.45, 0.03, 0.42, 0, 0.37, 0);
      pieza(grupo, blanco, 1.45, 0.04, 0.4, 0, 0, 0);
      pieza(grupo, blanco, 1.45, 0.33, 0.012, 0, 0.04, -0.2);
      for (const x of [-0.715, -0.26, 0.26, 0.715]) pieza(grupo, blanco, 0.02, 0.33, 0.4, x, 0.04, 0);
      pieza(grupo, blanco, 0.5, 0.018, 0.38, 0, 0.2, 0);
      pieza(grupo, '#b9b7b2', 0.5, 0.16, 0.018, 0, 0.04, 0.2);
      for (const x of [-0.4875, 0.4875]) {
        const cajon = new THREE.Group();
        pieza(cajon, blanco, 0.445, 0.33, 0.018, 0, 0, 0.19);
        pieza(cajon, blanco, 0.41, 0.012, 0.36, 0, 0.03, 0);
        for (const lado of [-0.2, 0.2]) pieza(cajon, blanco, 0.012, 0.2, 0.36, lado, 0.03, 0);
        pieza(cajon, '#c9c9c6', 0.16, 0.012, 0.012, x < 0 ? 0.1 : -0.1, 0.16, 0.205, { metalness: 0.5, roughness: 0.4 });
        cajon.position.set(x, 0.04, 0.012);
        grupo.add(movil(cajon, 'position.z', 0.012, 0.3));
      }
      return [{ x: 0, y: 0.4, ancho: 1.45, fondo: 0.42 }, { x: 0, y: 0.218, ancho: 0.5, fondo: 0.38 }];
    },
  },
  tele: {
    nombre: 'Tele', ancho: 1.23, fondo: 0.24, alto: 0.76, apoyado: true,
    construir(grupo) {
      const marco = material('#111113', { roughness: 0.45 });
      // Panel fino con marco mínimo, joroba trasera, cristal brillante y patas en uve.
      rb(grupo, marco, 1.23, 0.71, 0.022, 0, 0.05, 0.004, 0.006);
      rb(grupo, material('#1a1a1d', { roughness: 0.7 }), 0.9, 0.4, 0.04, 0, 0.1, -0.02, 0.02);
      const cristal = new THREE.Mesh(new THREE.PlaneGeometry(1.212, 0.686),
        new THREE.MeshPhysicalMaterial({ color: '#050508', roughness: 0.1, metalness: 0.2, clearcoat: 1, clearcoatRoughness: 0.05 }));
      cristal.position.set(0, 0.412, 0.0152);
      grupo.add(cristal);
      rosca(grupo, luzPropia('#c81e1e'), 0.002, 0.001, 0.57, 0.057, 0.0153, 'z', 10);
      for (const x of [-0.42, 0.42]) {
        rb(grupo, marco, 0.022, 0.055, 0.02, x, 0.006, 0, 0.004);
        for (const lado of [-1, 1]) {
          const pata = rb(grupo, marco, 0.014, 0.008, 0.125, x + lado * 0.012, 0, lado > 0 ? 0.055 : -0.055, 0.003);
          pata.rotation.y = lado * 0.2;
        }
      }
    },
  },
  balda_pared: {
    nombre: 'Balda de pared', ancho: 1.2, fondo: 0.2, alto: 0.09, apoyado: true,
    construir(grupo) {
      pieza(grupo, '#f1f0ec', 1.2, 0.03, 0.2, 0, 0, 0);
      pieza(grupo, '#f1f0ec', 1.2, 0.09, 0.015, 0, 0, -0.0925);
      return [{ x: 0, y: 0.03, ancho: 1.2, fondo: 0.18 }];
    },
  },
  vitrina_blanca_alta: {
    nombre: 'Vitrina blanca alta', ancho: 0.5, fondo: 0.37, alto: 1.65,
    construir: (grupo) => vitrinaBlanca(grupo, 1.65, [0.3, 0.64, 0.98, 1.33], 0.32, 1.33),
  },
  vitrina_blanca_baja: {
    nombre: 'Vitrina blanca baja', ancho: 0.5, fondo: 0.37, alto: 1.1,
    construir: (grupo) => vitrinaBlanca(grupo, 1.1, [0.3, 0.6, 0.88], 0.32, 0.88),
  },
  libreria_salon: {
    nombre: 'Librería de madera', ancho: 0.7, fondo: 0.45, alto: 2.1,
    construir(grupo) {
      const madera = '#b8743a';
      const superficies = carcasa(grupo, madera, 0.7, 0.75, 0.43, [0.4]);
      const abajo = puertaLisa('#c07c40', 0.69, 0.68, true);
      abajo.position.set(-0.345, 0.05, 0.225);
      grupo.add(abajo);
      // Cuerpo alto, menos profundo, pegado a la pared.
      const z = -0.075;
      for (const x of [-0.34, 0.34]) pieza(grupo, madera, 0.02, 1.35, 0.3, x, 0.75, z);
      pieza(grupo, madera, 0.66, 1.35, 0.008, 0, 0.75, -0.221);
      for (const y of [1.05, 1.33, 1.6, 2.08]) {
        pieza(grupo, madera, 0.66, 0.02, 0.3, 0, y, z);
        if (y < 2) superficies.push({ x: 0, y: y + 0.02, ancho: 0.66, fondo: 0.3 });
      }
      superficies.push({ x: 0, y: 0.75, ancho: 0.66, fondo: 0.3 });
      const arriba = puertaLisa('#c07c40', 0.66, 0.46, true);
      arriba.position.set(-0.33, 1.62, 0.084);
      grupo.add(arriba);
      return superficies;
    },
  },
  rinconera: {
    nombre: 'Rinconera', ancho: 0.42, fondo: 0.42, alto: 2.0,
    construir(grupo) {
      const cerezo = '#8a4326';
      const superficies = [];
      pieza(grupo, cerezo, 0.42, 2.0, 0.015, 0, 0, -0.2025);
      pieza(grupo, cerezo, 0.015, 2.0, 0.42, -0.2025, 0, 0);
      cuna(grupo, '#3a1c12', 0.38, 0.55, 0);
      for (const y of [0.55, 0.82, 1.08, 1.42, 1.72, 1.96]) {
        cuna(grupo, cerezo, 0.41, 0.025, y);
        if (y < 1.9) superficies.push({ x: -0.07, y: y + 0.025, ancho: 0.24, fondo: 0.24 });
      }
      const frente = new THREE.Group();
      frente.rotation.y = Math.PI / 4;
      for (const izquierda of [true, false]) {
        const puerta = puertaLisa(cerezo, 0.28, 0.5, izquierda, 0.015);
        puerta.position.set(izquierda ? -0.283 : 0.283, 0.03, 0.012);
        frente.add(puerta);
      }
      grupo.add(frente);
      return superficies;
    },
  },
  carrito: {
    nombre: 'Carrito verde', ancho: 0.45, fondo: 0.35, alto: 0.82,
    construir(grupo) {
      const verde = '#a9c3a0';
      const superficies = [];
      for (const x of [-0.21, 0.21]) for (const z of [-0.16, 0.16]) {
        pieza(grupo, verde, 0.02, 0.74, 0.02, x, 0.06, z);
        pieza(grupo, '#3a3a3a', 0.03, 0.06, 0.05, x, 0, z);
      }
      for (const y of [0.1, 0.4, 0.7]) {
        pieza(grupo, verde, 0.45, 0.012, 0.35, 0, y, 0);
        for (const z of [-0.17, 0.17]) pieza(grupo, verde, 0.45, 0.09, 0.01, 0, y, z);
        for (const x of [-0.22, 0.22]) pieza(grupo, verde, 0.01, 0.09, 0.35, x, y, 0);
        superficies.push({ x: 0, y: y + 0.012, ancho: 0.43, fondo: 0.33 });
      }
      pieza(grupo, verde, 0.02, 0.02, 0.3, 0.235, 0.8, 0);
      return superficies;
    },
  },
  sofa: {
    nombre: 'Sofá cama', ancho: 2.0, fondo: 0.95, alto: 0.9,
    construir(grupo) {
      const tela = '#2a2a30';
      pieza(grupo, '#1a1a1c', 1.9, 0.14, 0.85, 0, 0.04, 0);
      mullido(grupo, tela, 2.0, 0.24, 0.9, 0, 0.16, 0.02, 0.07);
      const respaldo = mullido(grupo, tela, 2.0, 0.6, 0.22, 0, 0.36, -0.36, 0.08);
      respaldo.rotation.x = -0.16;
      for (const x of [-0.55, 0.55]) {
        const cojin = mullido(grupo, '#34343c', 0.42, 0.36, 0.13, x, 0.4, -0.18, 0.05);
        cojin.rotation.x = -0.3;
      }
      return [{ x: 0, y: 0.4, ancho: 2.0, fondo: 0.6 }];
    },
  },
  estante_zigzag: {
    nombre: 'Estante vertical', ancho: 0.3, fondo: 0.28, alto: 1.9,
    construir(grupo) {
      const madera = '#d8c2a0';
      const superficies = [];
      pieza(grupo, madera, 0.22, 1.9, 0.03, 0, 0, -0.125);
      for (let i = 0; i < 7; i++) {
        const y = 0.02 + i * 0.29;
        const x = i % 2 ? 0.02 : -0.02;
        pieza(grupo, madera, 0.3, 0.05, 0.28, x, y, 0);
        superficies.push({ x, y: y + 0.05, ancho: 0.3, fondo: 0.28 });
      }
      return superficies;
    },
  },
  mesa: {
    nombre: 'Mesa', ancho: 1.4, fondo: 0.7, alto: 0.75,
    construir(grupo) {
      pieza(grupo, '#e3d0af', 1.4, 0.03, 0.7, 0, 0.72, 0, { roughness: 0.6 });
      for (const x of [-0.56, 0.56]) {
        pieza(grupo, '#ecebe6', 0.07, 0.03, 0.62, x, 0, 0);
        pieza(grupo, '#ecebe6', 0.06, 0.69, 0.08, x, 0.03, -0.05);
      }
      pieza(grupo, '#ecebe6', 1.06, 0.05, 0.03, 0, 0.62, -0.05);
      return [{ x: 0, y: 0.75, ancho: 1.4, fondo: 0.7 }];
    },
  },
  vitrina: {
    nombre: 'Vitrina', ancho: 0.8, fondo: 0.3, alto: 2.02,
    construir(grupo) {
      const carmesi = '#6f1f2b';
      const superficies = [];
      for (const [x, izquierda] of [[-0.2, true], [0.2, false]]) {
        superficies.push(...carcasa(grupo, carmesi, 0.4, 2.02, 0.28, [0.4, 0.8, 1.18, 1.5, 1.76], x));
        // Una sola puerta de cristal por módulo, de arriba abajo, con un travesaño.
        const puerta = puertaDeCristal(carmesi, 0.39, 1.98, izquierda);
        const travesano = new THREE.Mesh(cubo, material(carmesi));
        travesano.scale.set(0.3, 0.045, 0.02);
        travesano.position.set(0.195, 0.82, 0);
        travesano.castShadow = true;
        puerta.children[0].add(travesano);
        puerta.position.set(izquierda ? x - 0.195 : x + 0.195, 0.02, 0.15);
        grupo.add(puerta);
      }
      return superficies;
    },
  },
  expositor: {
    nombre: 'Expositor de madera', ancho: 0.95, fondo: 0.3, alto: 1.45,
    construir(grupo) {
      const madera = '#b9803f';
      const veta = '#3b2a1c';
      const liston = 0.035;
      const superficies = [];
      const ahumado = { transparent: true, opacity: 0.5, roughness: 0.15 };
      // Bandeja: marco de listones con una línea oscura y un cristal ahumado dentro.
      const bandeja = (x1, x2, y) => {
        const ancho = x2 - x1;
        const x = (x1 + x2) / 2;
        for (const z of [-0.1325, 0.1325]) {
          pieza(grupo, madera, ancho, liston, liston, x, y, z);
          pieza(grupo, veta, ancho, 0.005, liston + 0.002, x, y + 0.015, z);
        }
        for (const lado of [x1 + liston / 2, x2 - liston / 2]) pieza(grupo, madera, liston, liston, 0.23, lado, y, 0);
        pieza(grupo, '#5a4634', ancho - liston * 2, 0.008, 0.23, x, y + 0.02, 0, ahumado);
        superficies.push({ x, y: y + 0.028, ancho, fondo: 0.3 });
      };
      const poste = (x, y1, y2) => {
        for (const z of [-0.1325, 0.1325]) {
          pieza(grupo, madera, liston, y2 - y1, liston, x, y1, z);
          pieza(grupo, veta, 0.005, y2 - y1, liston + 0.002, x, y1, z);
        }
      };
      poste(-0.4575, 0, 1.42);
      poste(0.4575, 0, 1.42);
      // Tapa de madera maciza.
      pieza(grupo, madera, 0.97, 0.03, 0.32, 0, 1.42, 0);
      pieza(grupo, veta, 0.972, 0.005, 0.322, 0, 1.428, 0);
      superficies.push({ x: 0, y: 1.45, ancho: 0.95, fondo: 0.3 });
      // Nivel alto: tres bandejas iguales, las de los lados arriba y la del centro más baja.
      const tercio = 0.95 / 3;
      bandeja(-0.475, -tercio / 2, 1.05);
      bandeja(-tercio / 2, tercio / 2, 0.93);
      bandeja(tercio / 2, 0.475, 1.05);
      for (const x of [-tercio / 2, tercio / 2]) poste(x, 0.93, 1.085);
      // Bandeja entera, algo metida.
      bandeja(-0.44, 0.44, 0.64);
      for (const x of [-0.4575, 0.4575]) pieza(grupo, madera, 0.035, liston, 0.23, x, 0.64, 0);
      // Nivel bajo escalonado al revés: baja a la izquierda y alta a la derecha.
      bandeja(-0.475, 0, 0.27);
      bandeja(0, 0.475, 0.39);
      poste(0, 0.27, 0.425);
      bandeja(-0.475, 0.475, 0.05);
      return superficies;
    },
  },
  libreria: {
    nombre: 'Librería', ancho: 0.6, fondo: 0.28, alto: 1.8,
    construir(grupo) {
      return carcasa(grupo, '#1d1d20', 0.6, 1.8, 0.28, [0.36, 0.68, 1.0, 1.32]);
    },
  },
  armario: {
    nombre: 'Armario', ancho: 1.4, fondo: 0.6, alto: 2.01,
    construir(grupo) {
      const negro = '#262120';
      const superficies = [];
      // Módulo izquierdo: barra de colgar y cuatro cajones. Módulo derecho: baldas.
      superficies.push(...carcasa(grupo, negro, 0.7, 2.01, 0.56, [0.82], -0.35));
      superficies.push(...carcasa(grupo, negro, 0.7, 2.01, 0.56, [0.5, 1.0, 1.5], 0.35));
      pieza(grupo, '#c9c9c6', 0.64, 0.025, 0.025, -0.35, 1.62, 0, { metalness: 0.6, roughness: 0.35 });
      for (let i = 0; i < 4; i++) {
        pieza(grupo, '#eceae4', 0.64, 0.17, 0.02, -0.35, 0.08 + i * 0.185, 0.27);
      }
      for (const y of [0, 1.99]) {
        pieza(grupo, '#b9b9b6', 1.4, 0.02, 0.05, 0, y, 0.305, { metalness: 0.5, roughness: 0.4 });
      }
      const puerta = new THREE.Group();
      const ancho = 0.72;
      const alto = 1.95;
      pieza(puerta, negro, 0.03, alto, 0.025, -ancho / 2 + 0.015, 0, 0);
      pieza(puerta, negro, 0.03, alto, 0.025, ancho / 2 - 0.015, 0, 0);
      for (let i = 0; i <= 4; i++) {
        pieza(puerta, negro, ancho - 0.06, 0.02, 0.025, 0, Math.min(i * (alto / 4), alto - 0.02), 0);
      }
      pieza(puerta, '#c5ccd0', ancho - 0.06, alto - 0.04, 0.008, 0, 0.02, 0,
        { transparent: true, opacity: 0.82, roughness: 0.35 });
      puerta.position.set(0.34, 0.025, 0.305);
      grupo.add(movil(puerta, 'position.x', 0.34, -0.34));
      return superficies;
    },
  },
};

export function crearObjeto(datos) {
  const modelo = CATALOGO[datos.tipo];
  const grupo = new THREE.Group();
  grupo.name = datos.id;
  const superficies = modelo.construir(grupo) || [];
  grupo.userData.objeto = { ...datos, nombre: datos.nombre || modelo.nombre };
  grupo.userData.superficies = superficies;
  return grupo;
}

// Media huella en X y Z según el giro: la caja recta que envuelve al mueble girado cualquier ángulo.
export function huella(tipo, giro) {
  const { ancho, fondo } = CATALOGO[tipo];
  const angulo = giro * Math.PI / 180;
  const c = Math.abs(Math.cos(angulo));
  const s = Math.abs(Math.sin(angulo));
  return [(ancho * c + fondo * s) / 2, (ancho * s + fondo * c) / 2];
}

// Objetos que van encima de otro mueble o colgados: no chocan con los del suelo.
export function apoyado(tipo) {
  return !!(CATALOGO[tipo].apoyado || CATALOGO[tipo].sobremesa);
}

// Objetos pequeños que se posan sobre el mueble que tengan debajo.
export function sobremesa(tipo) {
  return !!CATALOGO[tipo].sobremesa;
}
