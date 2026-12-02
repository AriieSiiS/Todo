import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { ESTANCIAS, INTERRUPTORES, OBJETOS, MACIZOS } from './casa.js';
import { CATALOGO, apoyado, crearObjeto, sobremesa } from './objetos.js';
import { construirEstancia, LOSA, materialesDeCristal, pinturas, pinturasPared, cambiarSuelo } from './construir.js';

const AMBIENTES = {
  dia: { nombre: 'Día', fondo: ['#e4d9c6', '#a3957f'], cielo: 0xfff3e0, suelo: 0x8d8272, ambiente: 1.05,
    sol: 0xfff0d6, fuerza: 2.3, altura: 52, sombra: 0.32, cristal: 0x9fd0e8, brillo: 0.35, exposicion: 1.0 },
  atardecer: { nombre: 'Atardecer', fondo: ['#c98a72', '#4b2f3f'], cielo: 0xffd9bd, suelo: 0x6b5060, ambiente: 1.0,
    sol: 0xffb37a, fuerza: 2.1, altura: 36, sombra: 0.4, cristal: 0xffb070, brillo: 0.7, exposicion: 1.0 },
  noche: { nombre: 'Noche', fondo: ['#343a55', '#0d0e17'], cielo: 0x9fb0ea, suelo: 0x2a2d44, ambiente: 0.95,
    sol: 0xb9c6ff, fuerza: 1.1, altura: 48, sombra: 0.45, cristal: 0x5a70c0, brillo: 0.6, exposicion: 1.0 },
};

const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
renderer.outputColorSpace = THREE.SRGBColorSpace;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
document.body.prepend(renderer.domElement);

const scene = new THREE.Scene();
const camera = new THREE.OrthographicCamera(-5, 5, 5, -5, 0.1, 400);
const controls = new OrbitControls(camera, renderer.domElement);
controls.enableDamping = true;
controls.dampingFactor = 0.09;
controls.minPolarAngle = Math.PI * 0.08;
controls.maxPolarAngle = Math.PI * 0.42;
controls.screenSpacePanning = true;
controls.zoomToCursor = true;

const hemisferio = new THREE.HemisphereLight(0xffffff, 0x888888, 1);
const sol = new THREE.DirectionalLight(0xffffff, 2);
sol.castShadow = true;
sol.shadow.mapSize.set(2048, 2048);
sol.shadow.bias = -0.0004;
sol.shadow.normalBias = 0.025;
scene.add(hemisferio, sol, sol.target);

const sombraSuelo = new THREE.Mesh(
  new THREE.PlaneGeometry(400, 400),
  new THREE.ShadowMaterial({ opacity: 0.3 }),
);
sombraSuelo.rotation.x = -Math.PI / 2;
sombraSuelo.position.y = -LOSA - 0.001;
sombraSuelo.receiveShadow = true;
scene.add(sombraSuelo);

// La app sirve la maqueta en un puerto distinto cada vez que arranca y localStorage va por puerto.
// Las cookies no dependen del puerto, así que lo guardado va en cookies troceadas (y en localStorage de respaldo).
function leerGuardado(clave) {
  const trozos = [];
  for (const par of document.cookie.split('; ')) {
    const corte = par.indexOf('=');
    if (par.slice(0, corte).startsWith(`${clave}.`)) trozos[+par.slice(clave.length + 1, corte)] = par.slice(corte + 1);
  }
  if (trozos.length && !trozos.includes(undefined)) {
    try { return decodeURIComponent(trozos.join('')); } catch (_) { /* cookie rota: se prueba el respaldo */ }
  }
  try { return localStorage.getItem(clave); } catch (_) { return null; }
}
function guardar(clave, texto) {
  try { localStorage.setItem(clave, texto); } catch (_) { /* sin almacenamiento */ }
  const partes = encodeURIComponent(texto).match(/.{1,3000}/g) || [''];
  partes.forEach((parte, i) => { document.cookie = `${clave}.${i}=${parte}; max-age=31536000; path=/; SameSite=Lax`; });
  for (let i = partes.length; document.cookie.includes(`${clave}.${i}=`); i++) document.cookie = `${clave}.${i}=; max-age=0; path=/`;
}
function leerJson(clave, vacio) {
  try { return JSON.parse(leerGuardado(clave) || 'null') || vacio; } catch (_) { return vacio; }
}

// Ajustes de Ale: nombres propios de las salas y si se rotulan sobre la maqueta.
const ajustes = { nombres: {}, paredes: {}, muros: {}, suelos: {}, rotulos: false, ...leerJson('gemelo_ajustes', {}) };
const nombreSala = (datos) => ajustes.nombres[datos.id] || datos.nombre;

// Cada estancia es una pieza independiente con dos formas: encajada en la casa o sola.
const estancias = new Map();
for (const datos of ESTANCIAS) {
  const casa = construirEstancia(datos, ESTANCIAS, 'casa');
  const sola = construirEstancia(datos, ESTANCIAS, 'sola');
  const contenido = new THREE.Group();
  scene.add(casa, sola, contenido);
  estancias.set(datos.id, { datos, casa, sola, contenido });
}

// Objetos colocables: cada uno guarda su posición, giro y si está quitado.
const objetos = new Map();
let colocacion = {};
colocacion = leerJson('gemelo_objetos', {});
// Copias hechas desde el catálogo: se guardan aparte con todos sus datos.
let copias = [];
copias = leerJson('gemelo_copias', []);
if (!Array.isArray(copias)) copias = [];

// Colocación con la que sale cada mueble de la maqueta.
function deFabrica(datos) {
  const estado = { x: datos.x, z: datos.z, giro: datos.giro, quitado: !!datos.pendiente };
  if (datos.nivel !== undefined) estado.nivel = datos.nivel;
  return estado;
}
// Medidas propias de un mueble (Ale las ajusta a las reales): factores [ancho, alto, fondo] sobre las del catálogo.
const escalaDe = (objeto) => objeto.estado.escala || [1, 1, 1];
function huellaDe(objeto, giro = objeto.estado.giro) {
  const { ancho, fondo } = CATALOGO[objeto.datos.tipo];
  const [ex, , ez] = escalaDe(objeto);
  const angulo = giro * Math.PI / 180;
  const c = Math.abs(Math.cos(angulo));
  const s = Math.abs(Math.sin(angulo));
  return [(ancho * ex * c + fondo * ez * s) / 2, (ancho * ex * s + fondo * ez * c) / 2];
}
function anadirObjeto(datos, copia) {
  const grupo = crearObjeto(datos);
  // Los muebles comprados que aún no han llegado empiezan fuera de la maqueta.
  const estado = { ...deFabrica(datos), ...colocacion[datos.id] };
  if (estado.estancia && estancias.has(estado.estancia)) datos = { ...datos, estancia: estado.estancia };
  const objeto = { datos, grupo, estado, copia };
  objetos.set(datos.id, objeto);
  estancias.get(datos.estancia).contenido.add(grupo);
  return objeto;
}
for (const datos of OBJETOS) anadirObjeto(datos, false);
for (const datos of copias) {
  if (CATALOGO[datos.tipo] && estancias.has(datos.estancia) && !objetos.has(datos.id)) anadirObjeto(datos, true);
}

// Alturas donde puede apoyarse un objeto de sobremesa: el suelo y las baldas de los muebles que tiene debajo.
function alturas(objeto) {
  const lista = [0];
  for (const otro of objetos.values()) {
    if (otro === objeto || otro.estado.quitado || otro.datos.estancia !== objeto.datos.estancia || sobremesa(otro.datos.tipo)) continue;
    const [mx, mz] = huellaDe(otro);
    if (Math.abs(objeto.estado.x - otro.estado.x) > mx || Math.abs(objeto.estado.z - otro.estado.z) > mz) continue;
    const base = otro.datos.y || 0;
    const baldas = otro.grupo.userData.superficies;
    const alto = escalaDe(otro)[1];
    if (baldas.length) for (const balda of baldas) lista.push(base + balda.y * alto);
    else lista.push(base + CATALOGO[otro.datos.tipo].alto * alto);
  }
  return [...new Set(lista.map((valor) => Math.round(valor * 1000) / 1000))].sort((a, b) => a - b);
}
function nivelActual(objeto, lista) {
  return objeto.estado.nivel === undefined ? lista.length - 1 : Math.min(objeto.estado.nivel, lista.length - 1);
}

function colocar(objeto) {
  const { grupo, estado } = objeto;
  let y = objeto.datos.y || 0;
  if (sobremesa(objeto.datos.tipo)) {
    const lista = alturas(objeto);
    y = lista[nivelActual(objeto, lista)];
  }
  grupo.position.set(estado.x, y, estado.z);
  grupo.rotation.y = THREE.MathUtils.degToRad(estado.giro);
  grupo.scale.set(...escalaDe(objeto));
  grupo.visible = !estado.quitado;
}
for (const objeto of objetos.values()) colocar(objeto);

function colocacionActual() {
  const datos = {};
  // Solo se guarda lo que Ale ha cambiado: así un mueble que se recoloca en la maqueta llega a la app.
  for (const [id, objeto] of objetos) {
    if (objeto.copia || JSON.stringify(objeto.estado) !== JSON.stringify(deFabrica(objeto.datos))) datos[id] = objeto.estado;
  }
  const duplicados = [...objetos.values()].filter((objeto) => objeto.copia).map((objeto) => objeto.datos);
  return { objetos: datos, copias: duplicados };
}
function guardarColocacion() {
  const actual = colocacionActual();
  guardar('gemelo_objetos', JSON.stringify(actual.objetos));
  guardar('gemelo_copias', JSON.stringify(actual.copias));
}

// Interruptores y la luz de techo que encienden.
const luces = new Map();
const caja = new THREE.BoxGeometry(1, 1, 1);
for (const datos of INTERRUPTORES) {
  const estancia = estancias.get(datos.estancia);
  const interruptor = new THREE.Group();
  const placa = new THREE.Mesh(caja, new THREE.MeshStandardMaterial({ color: '#d9d6cf', roughness: 0.5 }));
  placa.scale.set(0.12, 0.08, 0.012);
  const tecla = new THREE.Mesh(caja, new THREE.MeshStandardMaterial({ color: '#f4f2ec', roughness: 0.4 }));
  tecla.scale.set(0.035, 0.05, 0.014);
  tecla.position.z = 0.008;
  tecla.rotation.x = 0.22;
  interruptor.add(placa, tecla);
  interruptor.position.set(datos.x + datos.mira[0] * 0.006, datos.y, datos.z + datos.mira[1] * 0.006);
  interruptor.rotation.y = Math.atan2(datos.mira[0], datos.mira[1]);
  interruptor.userData.interruptor = datos.id;
  estancia.contenido.add(interruptor);
  const centro = new THREE.Box3().setFromObject(estancia.sola).getCenter(new THREE.Vector3());
  const luz = new THREE.PointLight(0xffd6a0, 0, 8, 1.6);
  luz.position.set(centro.x, 2.5, centro.z);
  estancia.contenido.add(luz);
  luces.set(datos.id, { luz, tecla, encendida: false });
}

for (const m of MACIZOS) {
  const estancia = estancias.get(m.estancia);
  const pared = new THREE.Mesh(caja, pinturas.get(m.estancia));
  pared.scale.set(m.x2 - m.x1, m.alto, m.z2 - m.z1);
  pared.position.set((m.x1 + m.x2) / 2, m.alto / 2, (m.z1 + m.z2) / 2);
  pared.castShadow = true;
  pared.receiveShadow = true;
  estancia.contenido.add(pared);
}

// Partes móviles (puertas, correderas): se recogen una vez para animarlas.
const moviles = [];
scene.traverse((nodo) => { if (nodo.userData.animacion) moviles.push(nodo); });

function alternarMovil(nodo) {
  const animacion = nodo.userData.animacion;
  const objetivo = animacion.objetivo ? 0 : 1;
  for (const otro of moviles) {
    const a = otro.userData.animacion;
    if (otro === nodo || (animacion.clave && a.clave === animacion.clave)) a.objetivo = objetivo;
  }
}

function animar() {
  for (const nodo of moviles) {
    const a = nodo.userData.animacion;
    if (Math.abs(a.objetivo - a.estado) < 0.001) continue;
    a.estado += (a.objetivo - a.estado) * 0.14;
    const suave = a.estado * a.estado * (3 - 2 * a.estado);
    if (typeof a.propiedad === 'function') {
      a.propiedad(suave);
      continue;
    }
    const [parte, eje] = a.propiedad.split('.');
    nodo[parte][eje] = THREE.MathUtils.lerp(a.cerrado, a.abierto, suave);
  }
  for (const { luz, tecla, encendida } of luces.values()) {
    luz.intensity += ((encendida ? 14 : 0) - luz.intensity) * 0.12;
    tecla.rotation.x += ((encendida ? -0.22 : 0.22) - tecla.rotation.x) * 0.3;
  }
}

let vistaActual = 'casa';
let ambienteActual = 'dia';
let radioVista = 10;
const centroVista = new THREE.Vector3();

function gruposVisibles() {
  return [...estancias.values()].map((e) => (vistaActual === 'casa' ? e.casa : e.sola))
    .filter((grupo) => grupo.visible);
}

const cajaVista = new THREE.Box3();

// Encaja en pantalla lo que se está mostrando, dejando sitio a los botones.
function ajustarCamara() {
  const ancho = window.innerWidth;
  const alto = Math.max(window.innerHeight, 1);
  const aspecto = ancho / alto;
  camera.updateMatrixWorld();
  const derecha = new THREE.Vector3().setFromMatrixColumn(camera.matrixWorld, 0);
  const arriba = new THREE.Vector3().setFromMatrixColumn(camera.matrixWorld, 1);
  let mitadX = 0.5;
  let mitadY = 0.5;
  const esquina = new THREE.Vector3();
  for (let i = 0; i < 8; i++) {
    esquina.set(i & 1 ? cajaVista.max.x : cajaVista.min.x,
      i & 2 ? cajaVista.max.y : cajaVista.min.y,
      i & 4 ? cajaVista.max.z : cajaVista.min.z).sub(centroVista);
    mitadX = Math.max(mitadX, Math.abs(esquina.dot(derecha)));
    mitadY = Math.max(mitadY, Math.abs(esquina.dot(arriba)));
  }
  // El catálogo se abre por encima de la maqueta: la imagen no cambia al entrar en edición.
  const reserva = 0;
  const mitad = Math.max(mitadY * 1.22, mitadX * 1.1 / ((ancho - reserva) / alto));
  const desvio = mitad * aspecto * reserva / ancho;
  camera.left = -mitad * aspecto + desvio;
  camera.right = mitad * aspecto + desvio;
  camera.top = mitad * 1.06;
  camera.bottom = -mitad * 0.94;
  camera.updateProjectionMatrix();
  camaraPie.aspect = aspecto;
  camaraPie.updateProjectionMatrix();
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setSize(ancho, alto);
}

function colocarSol() {
  const ambiente = AMBIENTES[ambienteActual];
  // El sol no sigue a la cámara: las sombras se quedan quietas al girar la vista.
  // (sale del lado desde el que se mira cada vista por defecto, para que sus paredes queden iluminadas).
  const vista = vistaActual === 'casa' ? [1, 1] : estancias.get(vistaActual).datos.vista;
  const horizontal = new THREE.Vector3(vista[0], 0, vista[1]).normalize().applyAxisAngle(new THREE.Vector3(0, 1, 0), THREE.MathUtils.degToRad(38));
  const altura = THREE.MathUtils.degToRad(ambiente.altura);
  const direccion = horizontal.multiplyScalar(Math.cos(altura)).setY(Math.sin(altura));
  sol.position.copy(centroVista).addScaledVector(direccion, 60);
  sol.target.position.copy(centroVista);
  const alcance = radioVista * 1.6;
  Object.assign(sol.shadow.camera, { left: -alcance, right: alcance, top: alcance, bottom: -alcance, near: 1, far: 140 });
  sol.shadow.camera.updateProjectionMatrix();
}

function aplicarAmbiente(id) {
  ambienteActual = id;
  const a = AMBIENTES[id];
  document.body.style.background = `radial-gradient(circle at 50% 42%, ${a.fondo[0]} 0%, ${a.fondo[1]} 100%)`;
  hemisferio.color.set(a.cielo);
  hemisferio.groundColor.set(a.suelo);
  hemisferio.intensity = a.ambiente;
  sol.color.set(a.sol);
  sol.intensity = a.fuerza;
  sombraSuelo.material.opacity = a.sombra;
  renderer.toneMappingExposure = a.exposicion;
  for (const cristal of materialesDeCristal()) {
    cristal.emissive.set(a.cristal);
    cristal.emissiveIntensity = a.brillo;
  }
  colocarSol();
  marcarBotones();
  recordar();
}

function mostrar(id) {
  if (id !== 'casa' && !estancias.has(id)) id = 'casa';
  vistaActual = id;
  for (const [clave, estancia] of estancias) {
    estancia.casa.visible = id === 'casa';
    estancia.sola.visible = id === clave;
    estancia.contenido.visible = id === 'casa' || id === clave;
  }
  seleccionar(null);
  Object.assign(medida, { a: null, b: null, fija: false });
  pintarMedida();
  cajaVista.makeEmpty();
  for (const grupo of gruposVisibles()) cajaVista.expandByObject(grupo);
  const esfera = cajaVista.getBoundingSphere(new THREE.Sphere());
  centroVista.copy(esfera.center);
  radioVista = esfera.radius;
  const vista = id === 'casa' ? [1, 1] : estancias.get(id).datos.vista;
  const direccion = new THREE.Vector3(vista[0], 1.15, vista[1]).normalize();
  controls.target.copy(centroVista);
  camera.position.copy(centroVista).addScaledVector(direccion, 120);
  camera.zoom = 1;
  controls.update();
  if (pie.activa) situarPie();
  ajustarCamara();
  colocarSol();
  marcarBotones();
  recordar();
  if (modoEdicion && id !== 'casa') {
    seccionesAbiertas.add(id);
    pintarCatalogo();
  }
}

// En la vista individual se ocultan los muros que quedan entre la cámara y la estancia.
// ---- Vista a pie de suelo: cámara en perspectiva a la altura de los ojos, dentro de la casa ----
const camaraPie = new THREE.PerspectiveCamera(70, 1, 0.05, 200);
let camaraActiva = camera;
const pie = { activa: false, giro: 0, cabeceo: 0, teclas: new Set(), destino: null, mirando: null, antes: 0 };
// Coloca al visitante en el centro de la sala que se está viendo, mirando a lo largo.
function situarPie() {
  const { datos, sola } = estancias.get(vistaActual === 'casa' ? 'sala' : vistaActual);
  const r = datos.rects.reduce((a, b) => ((b.x2 - b.x1) * (b.z2 - b.z1) > (a.x2 - a.x1) * (a.z2 - a.z1) ? b : a));
  camaraPie.position.set((r.x1 + r.x2) / 2, 1.6, (r.z1 + r.z2) / 2);
  pie.giro = r.x2 - r.x1 > r.z2 - r.z1 ? Math.PI / 2 : 0;
  pie.cabeceo = -0.08;
  pie.destino = null;
  for (const muro of sola.userData.muros) muro.visible = true;
}
function alternarPie() {
  pie.activa = !pie.activa;
  camaraActiva = pie.activa ? camaraPie : camera;
  controls.enabled = !pie.activa;
  pie.teclas.clear();
  botonPie.setAttribute('aria-pressed', String(pie.activa));
  if (pie.activa) situarPie();
  ajustarCamara();
}
function moverPie() {
  const ahora = performance.now();
  const paso = Math.min((ahora - pie.antes) / 1000, 0.1);
  pie.antes = ahora;
  const tecla = (...nombres) => nombres.some((nombre) => pie.teclas.has(nombre));
  const avance = (tecla('w', 'arrowup') ? 1 : 0) - (tecla('s', 'arrowdown') ? 1 : 0);
  const lado = (tecla('d') ? 1 : 0) - (tecla('a') ? 1 : 0);
  pie.giro += ((tecla('arrowleft') ? 1 : 0) - (tecla('arrowright') ? 1 : 0)) * paso * 1.8;
  if (avance || lado) {
    pie.destino = null;
    const velocidad = 2.2 * paso;
    camaraPie.position.x += (-Math.sin(pie.giro) * avance + Math.cos(pie.giro) * lado) * velocidad;
    camaraPie.position.z += (-Math.cos(pie.giro) * avance - Math.sin(pie.giro) * lado) * velocidad;
  } else if (pie.destino) {
    camaraPie.position.lerp(pie.destino, 0.12);
    if (camaraPie.position.distanceTo(pie.destino) < 0.02) pie.destino = null;
  }
  camaraPie.rotation.set(pie.cabeceo, pie.giro, 0, 'YXZ');
}
window.addEventListener('keydown', (evento) => {
  if (!pie.activa || evento.ctrlKey || /^(INPUT|SELECT|TEXTAREA)$/.test(evento.target.tagName)) return;
  const nombre = evento.key.toLowerCase();
  if (!['w', 'a', 's', 'd', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright'].includes(nombre)) return;
  pie.teclas.add(nombre);
  evento.preventDefault();
});
window.addEventListener('keyup', (evento) => pie.teclas.delete(evento.key.toLowerCase()));
window.addEventListener('blur', () => pie.teclas.clear());

function ocultarMurosDelanteros() {
  if (vistaActual === 'casa' || pie.activa) return;
  const haciaCamara = camera.position.clone().sub(controls.target).setY(0).normalize();
  for (const muro of estancias.get(vistaActual).sola.userData.muros) {
    const [nx, nz] = muro.userData.normal;
    muro.visible = nx * haciaCamara.x + nz * haciaCamara.z < 0.2;
  }
}

// ---- Pulsar, seleccionar y arrastrar ----
const rayo = new THREE.Raycaster();
const puntero = new THREE.Vector2();
const planoSuelo = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
let modoEdicion = false;
let seleccionado = null;
let arrastre = null;
let pulsacion = null;
const marcaSeleccion = new THREE.BoxHelper(new THREE.Object3D(), 0xffd27a);
marcaSeleccion.visible = false;
scene.add(marcaSeleccion);

function apuntar(evento) {
  const marco = renderer.domElement.getBoundingClientRect();
  puntero.set(((evento.clientX - marco.left) / marco.width) * 2 - 1,
    -((evento.clientY - marco.top) / marco.height) * 2 + 1);
  rayo.setFromCamera(puntero, camaraActiva);
}

// Primer elemento visible bajo el puntero que cumpla la condición, subiendo por sus padres.
function buscar(condicion) {
  for (const toque of rayo.intersectObjects(scene.children, true)) {
    let visible = true;
    for (let nodo = toque.object; nodo; nodo = nodo.parent) visible = visible && nodo.visible;
    if (!visible || toque.object === sombraSuelo || toque.object === marcaSeleccion) continue;
    for (let nodo = toque.object; nodo; nodo = nodo.parent) {
      if (condicion(nodo)) return nodo;
    }
    return null;
  }
  return null;
}

// Punto de la maqueta bajo el puntero (lo primero visible que toca el rayo).
function puntoBajoPuntero() {
  for (const toque of rayo.intersectObjects(scene.children, true)) {
    let visible = true;
    for (let nodo = toque.object; nodo; nodo = nodo.parent) visible = visible && nodo.visible;
    if (visible && toque.object !== sombraSuelo && toque.object !== marcaSeleccion && !toque.object.userData.medida) return toque.point;
  }
  return null;
}

// Regla: dos pulsaciones marcan dos puntos y se muestra la distancia en planta entre ellos.
const medida = { activa: false, a: null, b: null, fija: false };
const materialMedida = new THREE.LineBasicMaterial({ color: '#ffd27a', depthTest: false });
const lineaMedida = new THREE.Line(new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3()]), materialMedida);
lineaMedida.renderOrder = 10;
lineaMedida.frustumCulled = false;
lineaMedida.userData.medida = true;
lineaMedida.visible = false;
scene.add(lineaMedida);
const extremosMedida = [0, 1].map(() => {
  const punto = new THREE.Mesh(new THREE.SphereGeometry(0.025, 12, 8), new THREE.MeshBasicMaterial({ color: '#ffd27a', depthTest: false }));
  punto.renderOrder = 10;
  punto.userData.medida = true;
  punto.visible = false;
  scene.add(punto);
  return punto;
});
function pintarMedida() {
  const etiqueta = document.getElementById('medida');
  const hay = medida.activa && medida.a && medida.b;
  lineaMedida.visible = extremosMedida[1].visible = !!hay;
  extremosMedida[0].visible = medida.activa && !!medida.a;
  etiqueta.hidden = !hay;
  if (medida.a) extremosMedida[0].position.copy(medida.a);
  if (!hay) return;
  extremosMedida[1].position.copy(medida.b);
  lineaMedida.geometry.setFromPoints([medida.a, medida.b]);
  etiqueta.textContent = `${medida.a.distanceTo(medida.b).toFixed(2).replace('.', ',')} m`;
}
function puntoDeMedida() {
  const punto = puntoBajoPuntero();
  // Se mide en planta: el punto baja en vertical hasta el suelo.
  return punto ? new THREE.Vector3(punto.x, 0.02, punto.z) : null;
}
function pulsarMedida() {
  const punto = puntoDeMedida();
  if (!punto) return;
  if (!medida.a || medida.fija) Object.assign(medida, { a: punto, b: null, fija: false });
  else Object.assign(medida, { b: punto, fija: true });
  pintarMedida();
}
function alternarMedida() {
  Object.assign(medida, { activa: !medida.activa, a: null, b: null, fija: false });
  botonMedir.setAttribute('aria-pressed', String(medida.activa));
  document.body.classList.toggle('midiendo', medida.activa);
  if (medida.activa) seleccionar(null);
  pintarMedida();
}

// Lleva la posición pedida al punto más cercano en que el mueble queda dentro de la estancia.
function encajar(objeto, estanciaId, x, z, giro) {
  const { tipo } = objeto.datos;
  let [mx, mz] = huellaDe(objeto, giro);
  // Los objetos de sobremesa pueden arrimarse a la pared en cualquier postura, para caber sobre los muebles.
  if (sobremesa(tipo)) mx = mz = Math.min(mx, mz);
  const margen = 0.07;
  let mejor = null;
  for (const r of estancias.get(estanciaId).datos.rects) {
    const x1 = r.x1 + margen + mx;
    const x2 = r.x2 - margen - mx;
    const z1 = r.z1 + margen + mz;
    const z2 = r.z2 - margen - mz;
    if (x1 > x2 + 0.001 || z1 > z2 + 0.001) continue;
    const nx = Math.min(Math.max(x, x1), Math.max(x1, x2));
    const nz = Math.min(Math.max(z, z1), Math.max(z1, z2));
    const distancia = Math.hypot(nx - x, nz - z);
    if (!mejor || distancia < mejor.distancia) mejor = { x: nx, z: nz, distancia };
  }
  return mejor;
}

// Los muebles pueden pisarse; los que se pisan se cubren de rojo para avisar.
const materialSolape = new THREE.MeshBasicMaterial({ color: '#ff3b30', transparent: true, opacity: 0.32, depthWrite: false });
const cajaSolape = new THREE.Box3();
function marcarSolapes() {
  const puestos = [...objetos.values()].filter((objeto) => !objeto.estado.quitado);
  const pisados = new Set();
  for (let i = 0; i < puestos.length; i++) {
    for (let j = i + 1; j < puestos.length; j++) {
      const a = puestos[i];
      const b = puestos[j];
      if (a.datos.estancia !== b.datos.estancia || apoyado(a.datos.tipo) || apoyado(b.datos.tipo)) continue;
      const [ax, az] = huellaDe(a);
      const [bx, bz] = huellaDe(b);
      if (Math.abs(a.estado.x - b.estado.x) < ax + bx - 0.004 && Math.abs(a.estado.z - b.estado.z) < az + bz - 0.004) {
        pisados.add(a).add(b);
      }
    }
  }
  for (const objeto of objetos.values()) {
    if (!pisados.has(objeto)) {
      if (objeto.rojo) objeto.rojo.visible = false;
      continue;
    }
    if (!objeto.rojo) {
      objeto.rojo = new THREE.Mesh(caja, materialSolape);
      objeto.rojo.raycast = () => {};
      objeto.rojo.renderOrder = 5;
      objeto.grupo.parent.add(objeto.rojo);
    }
    cajaSolape.setFromObject(objeto.grupo);
    cajaSolape.getCenter(objeto.rojo.position);
    cajaSolape.getSize(objeto.rojo.scale).addScalar(0.02);
    objeto.rojo.visible = true;
  }
}

// Acabados de suelo entre los que elegir; «original» es el que trae cada sala.
const ACABADOS = {
  original: ['Original'],
  baldosa_oscura: ['Baldosa oscura', { tipo: 'baldosa', color: '#5b5f62', junta: '#404346', lado: 0.45 }],
  baldosa_clara: ['Baldosa clara', { tipo: 'baldosa', color: '#e2dacb', junta: '#bdb4a3', lado: 0.33 }],
  baldosa_arena: ['Baldosa arena', { tipo: 'baldosa', color: '#d6c28e', junta: '#a8966a', lado: 0.33 }],
  barro: ['Barro rojo', { tipo: 'baldosa', color: '#8a4a3a', junta: '#5e3026', lado: 0.2 }],
  marmol: ['Mármol blanco', { tipo: 'baldosa', color: '#eceae4', junta: '#cfccc4', lado: 0.6 }],
  damero: ['Gres gris grande', { tipo: 'baldosa', color: '#a7a8a6', junta: '#8a8b89', lado: 0.6 }],
  roble: ['Tarima de roble', { tipo: 'madera', color: '#c9a26b', lado: 0.12 }],
  nogal: ['Tarima de nogal', { tipo: 'madera', color: '#7a5236', lado: 0.12 }],
  haya: ['Tarima clara', { tipo: 'madera', color: '#e0c79c', lado: 0.12 }],
  gris: ['Tarima gris', { tipo: 'madera', color: '#a39c92', lado: 0.14 }],
  hormigon: ['Hormigón pulido', { tipo: 'liso', color: '#9a9a96', grano: 0.025 }],
  moqueta: ['Moqueta beige', { tipo: 'liso', color: '#cdbfa6', grano: 0.06 }],
};
function ponerSuelo(datos) {
  const acabado = ACABADOS[ajustes.suelos[datos.id]];
  cambiarSuelo(datos.id, acabado?.[1] || datos.suelo);
}
for (const { datos } of estancias.values()) if (ajustes.suelos[datos.id]) ponerSuelo(datos);
const selectorSuelo = document.getElementById('suelo-acabado');
for (const [clave, [nombre]] of Object.entries(ACABADOS)) selectorSuelo.add(new Option(nombre, clave));
// El suelo elegido en edición: la barra de abajo deja cambiarle el acabado.
let sueloElegido = null;
function seleccionarSuelo(nodo) {
  seleccionar(null);
  sueloElegido = nodo.userData.suelo;
  marcaSeleccion.setFromObject(nodo);
  marcaSeleccion.visible = true;
  const barra = document.getElementById('seleccion');
  barra.hidden = false;
  barra.classList.add('suelo');
  document.getElementById('seleccion-nombre').textContent = `Suelo de ${nombreSala(estancias.get(sueloElegido).datos)}`;
  selectorSuelo.value = ACABADOS[ajustes.suelos[sueloElegido]] ? ajustes.suelos[sueloElegido] : 'original';
}
selectorSuelo.addEventListener('change', () => {
  if (!sueloElegido) return;
  if (selectorSuelo.value === 'original') delete ajustes.suelos[sueloElegido]; else ajustes.suelos[sueloElegido] = selectorSuelo.value;
  ponerSuelo(estancias.get(sueloElegido).datos);
  guardarAjustes();
});

// Una pared elegida en edición: la barra de abajo deja pintarla aparte del resto de su sala.
let paredElegida = null;
function seleccionarPared(nodo) {
  seleccionar(null);
  paredElegida = nodo.userData.pared;
  const { datos } = estancias.get(pinturasPared.get(paredElegida).estancia);
  marcaSeleccion.setFromObject(nodo);
  marcaSeleccion.visible = true;
  const barra = document.getElementById('seleccion');
  barra.hidden = false;
  barra.classList.add('pared');
  document.getElementById('seleccion-nombre').textContent = `Pared de ${nombreSala(datos)}`;
  document.getElementById('pared-color').value = ajustes.muros[paredElegida] || ajustes.paredes[datos.id] || datos.pared;
  document.getElementById('pared-quitar').disabled = !ajustes.muros[paredElegida];
}
function pintarParedElegida(color) {
  if (!paredElegida) return;
  if (color) ajustes.muros[paredElegida] = color; else delete ajustes.muros[paredElegida];
  const { datos } = estancias.get(pinturasPared.get(paredElegida).estancia);
  pintarPared(datos);
  document.getElementById('pared-color').value = color || ajustes.paredes[datos.id] || datos.pared;
  document.getElementById('pared-quitar').disabled = !color;
}

function seleccionar(objeto) {
  paredElegida = null;
  sueloElegido = null;
  document.getElementById('seleccion').classList.remove('pared', 'suelo');
  seleccionado = objeto;
  marcaSeleccion.visible = !!objeto;
  if (objeto) marcaSeleccion.setFromObject(objeto.grupo);
  const barra = document.getElementById('seleccion');
  barra.hidden = !objeto;
  if (objeto) document.getElementById('seleccion-nombre').textContent = objeto.grupo.userData.objeto.nombre;
  document.getElementById('altura').hidden = !objeto || !sobremesa(objeto.datos.tipo);
  ponerRotar();
  ponerMedidas();
}

// Sube o baja un objeto de sobremesa a la siguiente balda del mueble que tiene debajo.
function cambiarAltura() {
  if (!seleccionado) return;
  const lista = alturas(seleccionado);
  seleccionado.estado.nivel = (nivelActual(seleccionado, lista) + 1) % lista.length;
  cambiado();
  marcaSeleccion.setFromObject(seleccionado.grupo);
}

function avisar(texto) {
  const aviso = document.getElementById('aviso');
  aviso.textContent = texto;
  aviso.hidden = false;
  clearTimeout(avisar.reloj);
  avisar.reloj = setTimeout(() => { aviso.hidden = true; }, 2200);
}

function girarSeleccionado() {
  if (!seleccionado) return;
  const { datos, estado } = seleccionado;
  const giro = (estado.giro + 90) % 360;
  const sitio = encajar(seleccionado, datos.estancia, estado.x, estado.z, giro);
  if (!sitio) {
    avisar('Girado no cabe en esta estancia.');
    return;
  }
  Object.assign(estado, { x: sitio.x, z: sitio.z, giro });
  colocar(seleccionado);
  marcaSeleccion.setFromObject(seleccionado.grupo);
  cambiado();
  ponerRotar();
}
function ponerRotar() {
  if (!seleccionado) return;
  const giro = ((Math.round(seleccionado.estado.giro) % 360) + 360) % 360;
  document.getElementById('rotar').value = giro;
  document.getElementById('rotar-grados').textContent = `${giro}°`;
}

// Medidas reales: ancho, fondo y alto en centímetros; el mueble se estira hasta esas medidas.
const camposMedida = ['ancho', 'fondo', 'alto'].map((nombre) => document.getElementById(`medida-${nombre}`));
function ponerMedidas() {
  const caja = document.getElementById('medidas');
  if (!seleccionado) {
    caja.hidden = true;
    return;
  }
  const modelo = CATALOGO[seleccionado.datos.tipo];
  const [ex, ey, ez] = escalaDe(seleccionado);
  [modelo.ancho * ex, modelo.fondo * ez, modelo.alto * ey].forEach((metros, i) => { camposMedida[i].value = Math.round(metros * 1000) / 10; });
  document.getElementById('medidas-originales').disabled = !seleccionado.estado.escala;
}
function aplicarMedidas() {
  if (!seleccionado) return;
  const modelo = CATALOGO[seleccionado.datos.tipo];
  const [ancho, fondo, alto] = camposMedida.map((campo) => Math.min(Math.max(+campo.value || 0, 1), 1000) / 100);
  const escala = [ancho / modelo.ancho, alto / modelo.alto, fondo / modelo.fondo].map((valor) => Math.round(valor * 10000) / 10000);
  if (escala.every((valor) => Math.abs(valor - 1) < 0.002)) delete seleccionado.estado.escala; else seleccionado.estado.escala = escala;
  const { datos, estado } = seleccionado;
  const sitio = encajar(seleccionado, datos.estancia, estado.x, estado.z, estado.giro);
  if (sitio) Object.assign(estado, { x: sitio.x, z: sitio.z });
  colocar(seleccionado);
  marcaSeleccion.setFromObject(seleccionado.grupo);
  cambiado();
  ponerMedidas();
}
for (const campo of camposMedida) campo.addEventListener('change', aplicarMedidas);
document.getElementById('medidas-originales').addEventListener('click', () => {
  if (!seleccionado) return;
  delete seleccionado.estado.escala;
  ponerMedidas();
  aplicarMedidas();
});
document.getElementById('ver-medidas').addEventListener('click', () => {
  const caja = document.getElementById('medidas');
  caja.hidden = !caja.hidden;
  ponerMedidas();
});

// Rotación libre con el deslizador: gira en vivo y se anota en el historial al soltar.
function rotarSeleccionado(giro) {
  if (!seleccionado) return;
  const { datos, estado } = seleccionado;
  const sitio = encajar(seleccionado, datos.estancia, estado.x, estado.z, giro);
  if (!sitio) return;
  Object.assign(estado, { x: sitio.x, z: sitio.z, giro });
  colocar(seleccionado);
  marcaSeleccion.setFromObject(seleccionado.grupo);
  document.getElementById('rotar-grados').textContent = `${Math.round(giro)}°`;
}

// Historial de la edición: cada cambio guarda una foto de la colocación para poder deshacer y rehacer.
function fotoColocacion() {
  const estados = {};
  for (const [id, { estado }] of objetos) estados[id] = estado;
  return JSON.stringify({ estados, copias: [...objetos.values()].filter((objeto) => objeto.copia).map((objeto) => objeto.datos) });
}
let historial = [];
let pasoHistorial = 0;
function anotar() {
  const foto = fotoColocacion();
  if (foto === historial[pasoHistorial]) return;
  historial = historial.slice(Math.max(0, pasoHistorial - 98), pasoHistorial + 1);
  historial.push(foto);
  pasoHistorial = historial.length - 1;
  marcarHistorial();
}
function marcarHistorial() {
  document.getElementById('deshacer').disabled = pasoHistorial === 0;
  document.getElementById('rehacer').disabled = pasoHistorial >= historial.length - 1;
}
function recorrerHistorial(salto) {
  if (!modoEdicion || !historial[pasoHistorial + salto]) return;
  pasoHistorial += salto;
  ponerColocacion(JSON.parse(historial[pasoHistorial]));
  cambiado();
  marcarHistorial();
}
// Deja la maqueta con los estados dados (uno por mueble) y exactamente esas copias.
function ponerColocacion({ estados, copias: duplicados }) {
  seleccionar(null);
  for (const objeto of [...objetos.values()]) if (!estados[objeto.datos.id]) eliminar(objeto);
  for (const datos of duplicados) {
    if (objetos.has(datos.id)) continue;
    const nuevo = anadirObjeto(datos, true);
    nuevo.grupo.traverse((nodo) => { if (nodo.userData.animacion) moviles.push(nodo); });
  }
  for (const objeto of objetos.values()) {
    objeto.estado = estados[objeto.datos.id];
    const destino = objeto.estado.estancia;
    if (destino && estancias.has(destino) && destino !== objeto.datos.estancia) {
      objeto.datos.estancia = destino;
      estancias.get(destino).contenido.add(objeto.grupo);
    }
    colocar(objeto);
  }
}

// Distribuciones con nombre: fotos de la colocación para saltar de una a otra.
let distribuciones = leerJson('gemelo_distribuciones', {});
function pintarDistribuciones() {
  const lista = document.getElementById('distribuciones-lista');
  lista.textContent = '';
  for (const nombre of Object.keys(distribuciones)) {
    const fila = lista.appendChild(document.createElement('li'));
    fila.appendChild(document.createElement('span')).textContent = nombre;
    fila.append(boton('Cargar', () => cargarDistribucion(nombre)), boton('Borrar', () => {
      delete distribuciones[nombre];
      guardar('gemelo_distribuciones', JSON.stringify(distribuciones));
      pintarDistribuciones();
    }));
  }
}
function guardarDistribucion() {
  const campo = document.getElementById('distribucion-nombre');
  const nombre = campo.value.trim();
  if (!nombre) {
    avisar('Ponle un nombre a la distribución.');
    campo.focus();
    return;
  }
  distribuciones[nombre] = colocacionActual();
  guardar('gemelo_distribuciones', JSON.stringify(distribuciones));
  campo.value = '';
  pintarDistribuciones();
  avisar(`Distribución «${nombre}» guardada.`);
}
function cargarDistribucion(nombre) {
  const { objetos: cambios, copias: duplicados } = distribuciones[nombre];
  const estados = {};
  for (const objeto of objetos.values()) if (!objeto.copia) estados[objeto.datos.id] = cambios[objeto.datos.id] || deFabrica(objeto.datos);
  for (const datos of duplicados) estados[datos.id] = cambios[datos.id] || deFabrica(datos);
  // Se trabaja sobre una copia para que mover muebles después no cambie la distribución guardada.
  ponerColocacion(JSON.parse(JSON.stringify({ estados, copias: duplicados })));
  cambiado();
  avisar(`Distribución «${nombre}» cargada.`);
}

// Tras cualquier cambio: guardar, repasar solapes y repintar el catálogo.
function cambiado() {
  for (const objeto of objetos.values()) if (sobremesa(objeto.datos.tipo)) colocar(objeto);
  anotar();
  guardarColocacion();
  marcarSolapes();
  pintarCatalogo();
}

function quitar(objeto) {
  objeto.estado.quitado = true;
  colocar(objeto);
  if (seleccionado === objeto) seleccionar(null);
  cambiado();
}

function reponer(objeto) {
  // Un mueble por colocar entra en la estancia que se está viendo.
  if (objeto.datos.pendiente && vistaActual !== 'casa') {
    const r = estancias.get(vistaActual).datos.rects[0];
    const sitio = encajar(objeto, vistaActual, (r.x1 + r.x2) / 2, (r.z1 + r.z2) / 2, objeto.estado.giro);
    if (!sitio) {
      avisar('No cabe en esta estancia.');
      return;
    }
    objeto.datos.estancia = vistaActual;
    Object.assign(objeto.estado, { x: sitio.x, z: sitio.z, estancia: vistaActual });
    estancias.get(vistaActual).contenido.add(objeto.grupo);
  }
  objeto.estado.quitado = false;
  colocar(objeto);
  cambiado();
}

function duplicar(objeto) {
  const { tipo } = objeto.datos;
  const destino = vistaActual !== 'casa' ? vistaActual : objeto.datos.estancia;
  let x = objeto.estado.x + 0.3;
  let z = objeto.estado.z + 0.3;
  if (destino !== objeto.datos.estancia) {
    const r = estancias.get(destino).datos.rects[0];
    x = (r.x1 + r.x2) / 2;
    z = (r.z1 + r.z2) / 2;
  }
  const sitio = encajar(objeto, destino, x, z, objeto.estado.giro);
  if (!sitio) {
    avisar('No cabe en esta estancia.');
    return;
  }
  let numero = 1;
  while (objetos.has(`${tipo}_copia_${numero}`)) numero++;
  const nuevo = anadirObjeto({
    id: `${tipo}_copia_${numero}`, tipo, estancia: destino, x: sitio.x, z: sitio.z,
    giro: objeto.estado.giro, y: objeto.datos.y, nombre: objeto.datos.nombre,
  }, true);
  nuevo.grupo.traverse((nodo) => { if (nodo.userData.animacion) moviles.push(nodo); });
  colocar(nuevo);
  if (modoEdicion) seleccionar(nuevo);
  cambiado();
}

function eliminar(objeto) {
  if (seleccionado === objeto) seleccionar(null);
  objeto.grupo.traverse((nodo) => {
    const indice = moviles.indexOf(nodo);
    if (indice >= 0) moviles.splice(indice, 1);
  });
  objeto.grupo.removeFromParent();
  if (objeto.rojo) objeto.rojo.removeFromParent();
  objetos.delete(objeto.datos.id);
}

// Devuelve a su sitio solo los muebles de la habitación que se está viendo.
function restablecer() {
  if (vistaActual === 'casa') {
    avisar('Entra en una habitación para restablecerla.');
    return;
  }
  for (const objeto of [...objetos.values()]) {
    if (objeto.datos.estancia !== vistaActual) continue;
    if (objeto.copia) {
      eliminar(objeto);
      continue;
    }
    objeto.estado = deFabrica(objeto.datos);
    colocar(objeto);
  }
  seleccionar(null);
  cambiado();
}

// Miniatura de cada tipo de mueble: se dibuja una vez en un lienzo aparte y se guarda como imagen.
const miniaturas = new Map();
let pintor = null;
function miniatura(tipo) {
  if (miniaturas.has(tipo)) return miniaturas.get(tipo);
  if (!pintor) {
    const dibujante = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
    dibujante.setSize(192, 192, false);
    dibujante.toneMapping = THREE.ACESFilmicToneMapping;
    const escena = new THREE.Scene();
    const foco = new THREE.DirectionalLight('#ffffff', 2.2);
    foco.position.set(2, 5, 4);
    escena.add(new THREE.HemisphereLight('#ffffff', '#b8a890', 1.7), foco);
    pintor = { dibujante, escena, camara: new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 60) };
  }
  const { dibujante, escena, camara } = pintor;
  const grupo = crearObjeto({ id: 'miniatura', tipo });
  escena.add(grupo);
  const esfera = new THREE.Box3().setFromObject(grupo).getBoundingSphere(new THREE.Sphere());
  const radio = esfera.radius * 0.92;
  Object.assign(camara, { left: -radio, right: radio, top: radio, bottom: -radio });
  camara.position.copy(esfera.center).add(new THREE.Vector3(1, 0.8, 1.5).normalize().multiplyScalar(20));
  camara.lookAt(esfera.center);
  camara.updateProjectionMatrix();
  dibujante.render(escena, camara);
  const imagen = dibujante.domElement.toDataURL('image/png');
  escena.remove(grupo);
  miniaturas.set(tipo, imagen);
  return imagen;
}

// Catálogo: todos los muebles agrupados por estancia, puestos o quitados.
const seccionesAbiertas = new Set();
function pintarCatalogo() {
  const catalogo = document.getElementById('catalogo');
  if (!modoEdicion) return;
  catalogo.textContent = '';
  const porColocar = (objeto) => objeto.datos.pendiente && objeto.estado.quitado;
  const seccion = (id, nombre, suyos) => {
    if (!suyos.length) return;
    const bloque = document.createElement('details');
    bloque.open = seccionesAbiertas.has(id);
    bloque.addEventListener('toggle', () => {
      if (bloque.open) seccionesAbiertas.add(id); else seccionesAbiertas.delete(id);
    });
    const titulo = document.createElement('summary');
    titulo.textContent = `${nombre} (${suyos.length})`;
    const lista = document.createElement('ul');
    // Las miniaturas se dibujan al abrir cada sección, no todas de golpe.
    let pintada = false;
    const pintar = () => {
      if (pintada || !bloque.open) return;
      pintada = true;
      for (const objeto of suyos) {
      const fila = document.createElement('li');
      if (objeto.estado.quitado && !porColocar(objeto)) fila.className = 'quitado';
      const nombreObjeto = document.createElement('span');
      nombreObjeto.textContent = objeto.grupo.userData.objeto.nombre + (objeto.copia ? ' (copia)' : '')
        + (porColocar(objeto) ? '' : objeto.estado.quitado ? ' · quitado' : '');
      const acciones = document.createElement('div');
      acciones.append(boton('Duplicar', () => duplicar(objeto)));
      if (objeto.estado.quitado) {
        acciones.append(boton('Poner', () => reponer(objeto)));
        if (objeto.copia) acciones.append(boton('Eliminar', () => { eliminar(objeto); cambiado(); }));
      } else {
        acciones.append(boton('Quitar', () => quitar(objeto)));
      }
      const icono = document.createElement('img');
      icono.src = miniatura(objeto.datos.tipo);
      icono.alt = '';
      icono.draggable = false;
      fila.title = 'Arrástralo a la maqueta para colocarlo';
      fila.addEventListener('pointerdown', (evento) => {
        if (evento.target.closest('button')) return;
        evento.preventDefault();
        arrastreCatalogo = { objeto };
        document.body.classList.add('arrastrando');
      });
      fila.append(icono, nombreObjeto, acciones);
      lista.appendChild(fila);
      }
    };
    bloque.addEventListener('toggle', pintar);
    pintar();
    bloque.append(titulo, lista);
    catalogo.appendChild(bloque);
  };
  const todos = [...objetos.values()];
  seccion('por_colocar', 'Por colocar', todos.filter(porColocar));
  for (const { datos } of estancias.values()) {
    seccion(datos.id, nombreSala(datos), todos.filter((objeto) => objeto.datos.estancia === datos.id && !porColocar(objeto)));
  }
}

function alternarEdicion() {
  modoEdicion = !modoEdicion;
  document.getElementById('panel').hidden = !modoEdicion;
  document.body.classList.toggle('editando', modoEdicion);
  document.getElementById('deshacer').hidden = document.getElementById('rehacer').hidden = !modoEdicion;
  if (modoEdicion) seccionesAbiertas.add('por_colocar');
  botonEditar.setAttribute('aria-pressed', String(modoEdicion));
  if (!modoEdicion) seleccionar(null);
  if (vistaActual !== 'casa') seccionesAbiertas.add(vistaActual);
  pintarCatalogo();
}

// Mueve un mueble al punto pedido (sin salirse de su estancia).
function llevar(objeto, x, z) {
  const redondear = (valor) => Math.round(valor * 1000) / 1000;
  const { datos, estado } = objeto;
  x = redondear(x);
  z = redondear(z);
  // Un objeto de sobremesa que no cabe atravesado en el mueble de debajo se gira solo para caber.
  if (sobremesa(datos.tipo)) {
    const [ox, oz] = huellaDe(objeto);
    for (const otro of objetos.values()) {
      if (otro === objeto || otro.estado.quitado || otro.datos.estancia !== datos.estancia || sobremesa(otro.datos.tipo) || otro.datos.y) continue;
      const [fx, fz] = huellaDe(otro);
      if (Math.abs(x - otro.estado.x) > fx || Math.abs(z - otro.estado.z) > fz) continue;
      if ((ox > fx + 0.02 || oz > fz + 0.02) && oz <= fx + 0.02 && ox <= fz + 0.02) estado.giro = (estado.giro + 90) % 360;
      break;
    }
  }
  const sitio = encajar(objeto, datos.estancia, x, z, estado.giro);
  if (!sitio) return;
  estado.x = sitio.x;
  estado.z = sitio.z;
  colocar(objeto);
  marcaSeleccion.setFromObject(objeto.grupo);
  marcarSolapes();
}

const lienzo = renderer.domElement;
lienzo.addEventListener('wheel', (evento) => {
  if (!pie.activa) return;
  const metros = -evento.deltaY * 0.002;
  camaraPie.position.x -= Math.sin(pie.giro) * metros;
  camaraPie.position.z -= Math.cos(pie.giro) * metros;
  pie.destino = null;
}, { passive: true });
lienzo.addEventListener('pointerdown', (evento) => {
  pulsacion = [evento.clientX, evento.clientY];
  if (pie.activa) pie.mirando = [evento.clientX, evento.clientY];
  if (!modoEdicion || medida.activa) return;
  apuntar(evento);
  const grupo = buscar((nodo) => nodo.userData.objeto);
  if (!grupo) return;
  const objeto = objetos.get(grupo.userData.objeto.id);
  seleccionar(objeto);
  const punto = rayo.ray.intersectPlane(planoSuelo, new THREE.Vector3());
  if (!punto) return;
  arrastre = { objeto, dx: objeto.estado.x - punto.x, dz: objeto.estado.z - punto.z };
  controls.enabled = false;
  lienzo.setPointerCapture(evento.pointerId);
});
lienzo.addEventListener('pointermove', (evento) => {
  if (medida.activa && medida.a && !medida.fija) {
    apuntar(evento);
    medida.b = puntoDeMedida() || medida.b;
    pintarMedida();
  }
  // A pie de suelo, arrastrar sin tener un mueble cogido gira la mirada.
  if (pie.mirando && !arrastre) {
    pie.giro -= (evento.clientX - pie.mirando[0]) * 0.005;
    pie.cabeceo = Math.min(Math.max(pie.cabeceo - (evento.clientY - pie.mirando[1]) * 0.005, -1.2), 1.2);
    pie.mirando = [evento.clientX, evento.clientY];
  }
  if (!arrastre) return;
  if (!arrastre.movido && Math.hypot(evento.clientX - pulsacion[0], evento.clientY - pulsacion[1]) < 5) return;
  arrastre.movido = true;
  apuntar(evento);
  const punto = rayo.ray.intersectPlane(planoSuelo, new THREE.Vector3());
  if (!punto) return;
  llevar(arrastre.objeto, punto.x + arrastre.dx, punto.z + arrastre.dz);
});

// Arrastrar una ficha del catálogo hasta la maqueta: el mueble aparece bajo el puntero y se suelta donde se quiera.
let arrastreCatalogo = null;
window.addEventListener('pointermove', (evento) => {
  if (!arrastreCatalogo || document.elementFromPoint(evento.clientX, evento.clientY) !== lienzo) return;
  const { objeto } = arrastreCatalogo;
  if (objeto.estado.quitado) reponer(objeto);
  if (objeto.estado.quitado) return;
  apuntar(evento);
  const punto = rayo.ray.intersectPlane(planoSuelo, new THREE.Vector3());
  if (!punto) return;
  arrastreCatalogo.movido = true;
  if (seleccionado !== objeto) seleccionar(objeto);
  llevar(objeto, punto.x, punto.z);
});
window.addEventListener('pointerup', () => {
  if (arrastreCatalogo?.movido) cambiado();
  arrastreCatalogo = null;
  document.body.classList.remove('arrastrando');
});
lienzo.addEventListener('pointerup', (evento) => {
  pie.mirando = null;
  if (arrastre) {
    arrastre = null;
    controls.enabled = !pie.activa;
    anotar();
    guardarColocacion();
    marcarSolapes();
    return;
  }
  if (!pulsacion || Math.hypot(evento.clientX - pulsacion[0], evento.clientY - pulsacion[1]) > 5) return;
  apuntar(evento);
  if (medida.activa) {
    pulsarMedida();
    return;
  }
  if (modoEdicion) {
    const fijo = buscar((nodo) => nodo.userData.pared || nodo.userData.suelo);
    if (fijo?.userData.pared) seleccionarPared(fijo); else if (fijo) seleccionarSuelo(fijo); else seleccionar(null);
    return;
  }
  const nodo = buscar((n) => n.userData.animacion || n.userData.interruptor || n.userData.lampara);
  if (!nodo) {
    // A pie de suelo, pulsar el suelo lleva hasta ese punto.
    const punto = pie.activa && rayo.ray.intersectPlane(planoSuelo, new THREE.Vector3());
    if (punto && buscar((n) => n.userData.suelo)) pie.destino = punto.setY(1.6);
    return;
  }
  if (nodo.userData.lampara) {
    const lampara = nodo.userData.lampara;
    lampara.encendida = !lampara.encendida;
    lampara.luz.intensity = lampara.encendida ? 2.4 : 0;
    nodo.material.emissiveIntensity = lampara.encendida ? 1.5 : 0.06;
  } else if (nodo.userData.interruptor) {
    const luz = luces.get(nodo.userData.interruptor);
    luz.encendida = !luz.encendida;
  } else {
    alternarMovil(nodo);
  }
});

function boton(texto, alPulsar) {
  const elemento = document.createElement('button');
  elemento.type = 'button';
  elemento.textContent = texto;
  elemento.addEventListener('click', alPulsar);
  return elemento;
}

const barraEstancias = document.getElementById('estancias');
const barraAmbientes = document.getElementById('ambientes');
const botones = new Map();
botones.set('casa', barraEstancias.appendChild(boton('Toda la casa', () => mostrar('casa'))));
for (const { datos } of estancias.values()) {
  botones.set(datos.id, barraEstancias.appendChild(boton(nombreSala(datos), () => mostrar(datos.id))));
}
for (const [id, ambiente] of Object.entries(AMBIENTES)) {
  botones.set(`ambiente:${id}`, barraAmbientes.appendChild(boton(ambiente.nombre, () => aplicarAmbiente(id))));
}

const herramientas = document.getElementById('herramientas');
for (const [id, signo, nombre, salto] of [['deshacer', '←', 'Deshacer', -1], ['rehacer', '→', 'Rehacer', 1]]) {
  const flecha = herramientas.appendChild(boton(signo, () => recorrerHistorial(salto)));
  flecha.id = id;
  flecha.title = nombre;
  flecha.setAttribute('aria-label', nombre);
  flecha.hidden = true;
}
window.addEventListener('keydown', (evento) => {
  if (!modoEdicion || !evento.ctrlKey) return;
  const tecla = evento.key.toLowerCase();
  if (tecla !== 'z' && tecla !== 'y') return;
  evento.preventDefault();
  recorrerHistorial(tecla === 'y' || evento.shiftKey ? 1 : -1);
});
const botonPie = herramientas.appendChild(boton('A pie', alternarPie));
botonPie.setAttribute('aria-pressed', 'false');
botonPie.title = 'Ver la casa desde dentro: arrastra para mirar, W A S D o las flechas para andar, pulsa el suelo para ir allí';
const botonMedir = herramientas.appendChild(boton('Medir', alternarMedida));
botonMedir.setAttribute('aria-pressed', 'false');
botonMedir.title = 'Pulsa dos puntos de la maqueta para ver la distancia entre ellos';
const botonEditar = herramientas.appendChild(boton('Editar', alternarEdicion));
botonEditar.setAttribute('aria-pressed', 'false');
document.getElementById('girar').addEventListener('click', girarSeleccionado);
document.getElementById('rotar').addEventListener('input', (evento) => rotarSeleccionado(+evento.target.value));
document.getElementById('rotar').addEventListener('change', cambiado);
document.getElementById('altura').addEventListener('click', cambiarAltura);
document.getElementById('quitar').addEventListener('click', () => { if (seleccionado) quitar(seleccionado); });
document.getElementById('duplicar').addEventListener('click', () => { if (seleccionado) duplicar(seleccionado); });
document.getElementById('restablecer').addEventListener('click', restablecer);

function marcarBotones() {
  document.getElementById('restablecer').textContent = vistaActual === 'casa'
    ? 'Restablecer una habitación' : `Restablecer ${nombreSala(estancias.get(vistaActual).datos)}`;
  for (const [id, elemento] of botones) {
    elemento.setAttribute('aria-pressed', String(id === vistaActual || id === `ambiente:${ambienteActual}`));
  }
}

function recordar() {
  guardar('gemelo', JSON.stringify({ vista: vistaActual, ambiente: ambienteActual }));
}

const guardado = leerJson('gemelo', {});
const parametros = new URLSearchParams(location.search);
ambienteActual = AMBIENTES[parametros.get('ambiente') || guardado.ambiente] ? (parametros.get('ambiente') || guardado.ambiente) : 'dia';
mostrar(parametros.get('vista') || guardado.vista || 'casa');
aplicarAmbiente(ambienteActual);
marcarSolapes();
anotar();
// Para las comprobaciones automáticas de la maqueta.
if (parametros.has('prueba')) window.prueba = { objetos, moviles, camera, controls, colocar, reponer };

window.addEventListener('resize', ajustarCamara);

// La app esconde su panel lateral cuando el visor se lo pide: la maqueta ocupa siempre todo el ancho.
function pedirTodoElAncho() {
  try { window.flutter_inappwebview?.callHandler('modoEdicion', true); } catch (_) { /* fuera de la app */ }
}
window.addEventListener('flutterInAppWebViewPlatformReady', pedirTodoElAncho);
pedirTodoElAncho();

// Rótulos con el nombre de cada sala, pegados al centro de su parte más grande.
const capaRotulos = document.getElementById('rotulos');
const rotulos = [];
for (const { datos } of estancias.values()) {
  const mayor = datos.rects.reduce((a, b) => ((b.x2 - b.x1) * (b.z2 - b.z1) > (a.x2 - a.x1) * (a.z2 - a.z1) ? b : a));
  const elemento = capaRotulos.appendChild(document.createElement('span'));
  elemento.textContent = nombreSala(datos);
  rotulos.push({ datos, elemento, punto: new THREE.Vector3((mayor.x1 + mayor.x2) / 2, 1.3, (mayor.z1 + mayor.z2) / 2) });
}
const puntoRotulo = new THREE.Vector3();
function colocarRotulos() {
  capaRotulos.hidden = !ajustes.rotulos;
  if (!ajustes.rotulos) return;
  for (const { datos, elemento, punto } of rotulos) {
    elemento.hidden = vistaActual !== 'casa' && vistaActual !== datos.id;
    if (elemento.hidden) continue;
    puntoRotulo.copy(punto).project(camaraActiva);
    elemento.style.visibility = puntoRotulo.z > 1 ? 'hidden' : 'visible';
    elemento.style.transform = `translate(-50%, -50%) translate(${((puntoRotulo.x + 1) / 2 * window.innerWidth).toFixed(1)}px, ${((1 - puntoRotulo.y) / 2 * window.innerHeight).toFixed(1)}px)`;
  }
}

// Zona de ajustes: mostrar los nombres y renombrar cada sala.
function guardarAjustes() {
  guardar('gemelo_ajustes', JSON.stringify(ajustes));
}
const verNombres = document.getElementById('ver-nombres');
verNombres.checked = ajustes.rotulos;
verNombres.addEventListener('change', () => {
  ajustes.rotulos = verNombres.checked;
  guardarAjustes();
});
// Cada sala lleva su nombre y, al lado, el color con que se pintan sus paredes.
const coloresPared = new Map();
function pintarPared(datos) {
  const color = ajustes.paredes[datos.id] || datos.pared;
  pinturas.get(datos.id).color.set(color);
  // Las paredes pintadas aparte conservan su color; las demás siguen al de la sala.
  for (const [clave, pared] of pinturasPared) {
    if (pared.estancia === datos.id) pared.material.color.set(ajustes.muros[clave] || color);
  }
  coloresPared.get(datos.id).value = color;
}
for (const rotulo of rotulos) {
  const { datos } = rotulo;
  const fila = document.getElementById('nombres-salas').appendChild(document.createElement('div'));
  const campo = fila.appendChild(document.createElement('input'));
  const color = fila.appendChild(document.createElement('input'));
  color.type = 'color';
  color.title = `Color de las paredes de ${datos.nombre}`;
  color.setAttribute('aria-label', color.title);
  coloresPared.set(datos.id, color);
  pintarPared(datos);
  color.addEventListener('input', () => {
    if (color.value === datos.pared) delete ajustes.paredes[datos.id]; else ajustes.paredes[datos.id] = color.value;
    pintarPared(datos);
  });
  color.addEventListener('change', guardarAjustes);
  campo.type = 'text';
  campo.maxLength = 24;
  campo.placeholder = datos.nombre;
  campo.value = ajustes.nombres[datos.id] || '';
  campo.setAttribute('aria-label', `Nombre de ${datos.nombre}`);
  campo.addEventListener('input', () => {
    const texto = campo.value.trim();
    if (texto && texto !== datos.nombre) ajustes.nombres[datos.id] = texto; else delete ajustes.nombres[datos.id];
    guardarAjustes();
    rotulo.elemento.textContent = botones.get(datos.id).textContent = nombreSala(datos);
    marcarBotones();
  });
  campo.addEventListener('change', pintarCatalogo);
}
document.getElementById('pared-color').addEventListener('input', (evento) => pintarParedElegida(evento.target.value));
document.getElementById('pared-color').addEventListener('change', guardarAjustes);
document.getElementById('pared-quitar').addEventListener('click', () => {
  pintarParedElegida(null);
  guardarAjustes();
});
document.getElementById('distribucion-guardar').addEventListener('click', guardarDistribucion);
document.getElementById('distribucion-nombre').addEventListener('keydown', (evento) => { if (evento.key === 'Enter') guardarDistribucion(); });
pintarDistribuciones();
document.getElementById('colores-originales').addEventListener('click', () => {
  ajustes.paredes = {};
  ajustes.muros = {};
  ajustes.suelos = {};
  seleccionar(null);
  for (const { datos } of rotulos) ponerSuelo(datos);
  for (const { datos } of rotulos) pintarPared(datos);
  guardarAjustes();
});

function fotograma() {
  if (pie.activa) moverPie(); else controls.update();
  ocultarMurosDelanteros();
  animar();
  renderer.render(scene, camaraActiva);
  colocarRotulos();
  if (medida.activa && medida.a && medida.b) {
    puntoRotulo.copy(medida.a).add(medida.b).multiplyScalar(0.5).project(camaraActiva);
    document.getElementById('medida').style.transform = `translate(-50%, -150%) translate(${((puntoRotulo.x + 1) / 2 * window.innerWidth).toFixed(1)}px, ${((1 - puntoRotulo.y) / 2 * window.innerHeight).toFixed(1)}px)`;
  }
  requestAnimationFrame(fotograma);
}
fotograma();

// Integraciones de la app (luces, persianas, clima, selección) apartadas por ahora:
// Todo sigue llamando a estas funciones y el visor nuevo las ignora hasta reengancharlas.
const ESTANCIAS_ANTIGUAS = { dormitorio: 'c2', habitacion_vacia: 'c1', pasillo: 'pasillo', bano: 'bano' };
window.enfocarCasa = () => mostrar('casa');
window.enfocarHabitacion = (id) => mostrar(ESTANCIAS_ANTIGUAS[id] || id);
for (const nombre of ['actualizarLuz', 'actualizarLuzPasillo', 'actualizarLuzSegundaHabitacion',
  'actualizarAmbiente', 'actualizarPersiana', 'actualizarPersianas', 'enfocarObjeto', 'alternarPuerta']) {
  window[nombre] = () => {};
}
