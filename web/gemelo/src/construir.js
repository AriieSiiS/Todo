import * as THREE from 'three';
import { ALTURA_MUROS, HUECOS, MUROS } from './casa.js';
import { texturaSuelo } from './texturas.js';
import { texturaVeta } from './objetos.js';

export const CANTO = '#efe9dc';       // color de cantos, marcos y cara exterior
const GROSOR_INTERIOR = 0.07;         // media pared hacia dentro de la estancia
const GROSOR_EXTERIOR = 0.14;         // refuerzo hacia fuera en fachada o en vista individual
export const LOSA = 0.2;              // grosor de la base
export const ALTURA_CORTE = ALTURA_MUROS; // en la vista de toda la casa los muros van a toda su altura
const TOLERANCIA = 0.02;

const caja = new THREE.BoxGeometry(1, 1, 1);
const materiales = new Map();
function material(color, extra = {}) {
  const { map, ...resto } = extra;
  const clave = color + JSON.stringify(resto) + (map ? map.uuid : '');
  if (!materiales.has(clave)) {
    materiales.set(clave, new THREE.MeshStandardMaterial({ color, roughness: 0.9, ...extra }));
  }
  return materiales.get(clave);
}
const texturas = new Map();
// Pintura de cada estancia: un material propio por sala, para poder repintarla desde los ajustes.
export const pinturas = new Map();
function pinturaDe(estancia) {
  if (!pinturas.has(estancia.id)) pinturas.set(estancia.id, new THREE.MeshStandardMaterial({ color: estancia.pared, roughness: 0.9 }));
  return pinturas.get(estancia.id);
}
// Cada pared (todos los tramos de una estancia sobre la misma línea) tiene además su propio material,
// para poder pintarla aparte del resto de la sala.
export const pinturasPared = new Map();
function pinturaDePared(estancia, clave) {
  if (!pinturasPared.has(clave)) {
    pinturasPared.set(clave, { estancia: estancia.id, material: new THREE.MeshStandardMaterial({ color: estancia.pared, roughness: 0.9 }) });
  }
  return pinturasPared.get(clave).material;
}

function dentro(x, z, estancias) {
  return estancias.some((e) => e.rects.some((r) =>
    x > r.x1 && x < r.x2 && z > r.z1 && z < r.z2));
}

// Tramos de muro que rodean una estancia, deducidos del plano.
function tramos(estancia, vecinas) {
  const lista = [];
  for (const r of estancia.rects) {
    const lados = [
      { eje: 'h', c: r.z1, a: r.x1, b: r.x2, n: [0, -1] },
      { eje: 'h', c: r.z2, a: r.x1, b: r.x2, n: [0, 1] },
      { eje: 'v', c: r.x1, a: r.z1, b: r.z2, n: [-1, 0] },
      { eje: 'v', c: r.x2, a: r.z1, b: r.z2, n: [1, 0] },
    ];
    for (const lado of lados) {
      const punto = (u, d) => lado.eje === 'h'
        ? [u, lado.c + lado.n[1] * d] : [lado.c + lado.n[0] * d, u];
      for (const muro of MUROS) {
        if (muro.eje !== lado.eje || Math.abs(muro.c - lado.c) > TOLERANCIA) continue;
        const desde = Math.max(lado.a, muro.a);
        const hasta = Math.min(lado.b, muro.b);
        if (hasta - desde < 0.05) continue;
        const cortes = new Set([desde, hasta]);
        for (const otra of vecinas) {
          for (const o of otra.rects) {
            const [oa, ob] = lado.eje === 'h' ? [o.x1, o.x2] : [o.z1, o.z2];
            for (const corte of [oa, ob]) {
              // Un hueco (un arco ancho, por ejemplo) no se parte por la mitad.
              if (muro.huecos.some((hueco) => corte > hueco.a - 0.01 && corte < hueco.b + 0.01)) continue;
              if (corte > desde + 0.05 && corte < hasta - 0.05) cortes.add(corte);
            }
          }
        }
        const orden = [...cortes].sort((p, q) => p - q);
        for (let i = 0; i < orden.length - 1; i++) {
          const a = orden[i];
          const b = orden[i + 1];
          const fuera = punto((a + b) / 2, 0.3);
          const exterior = !dentro(fuera[0], fuera[1], vecinas);
          const esquina = (u, sentido) => {
            if (Math.abs(u - (sentido < 0 ? lado.a : lado.b)) > TOLERANCIA) return false;
            const p = punto(u + sentido * 0.2, -0.2);
            return !dentro(p[0], p[1], vecinas);
          };
          lista.push({
            ...lado, a, b, exterior,
            esquinaA: exterior && esquina(a, -1),
            esquinaB: exterior && esquina(b, 1),
            huecos: muro.huecos
              .filter((hueco) => (hueco.a + hueco.b) / 2 > a && (hueco.a + hueco.b) / 2 < b)
              .sort((p, q) => p.a - q.a),
          });
        }
      }
    }
  }
  return lista;
}

function construirTramo(tramo, estancia, alturaMaxima, detalle) {
  const grupo = new THREE.Group();
  grupo.userData.normal = tramo.n;
  const signo = tramo.eje === 'h' ? tramo.n[1] : tramo.n[0];
  const canto = material(CANTO);
  grupo.userData.pared = `${estancia.id}|${tramo.eje}|${tramo.c.toFixed(2)}|${signo}`;
  const pintura = pinturaDePared(estancia, grupo.userData.pared);

  // u = a lo largo del muro, d = distancia a la línea del plano hacia fuera.
  function pieza(u1, u2, y1, y2, d1, d2, mats, sombras = true) {
    y2 = Math.min(y2, alturaMaxima);
    if (u2 - u1 < 0.001 || y2 - y1 < 0.001) return null;
    const malla = new THREE.Mesh(caja, mats);
    const centro = tramo.c + signo * (d1 + d2) / 2;
    if (tramo.eje === 'h') {
      malla.scale.set(u2 - u1, y2 - y1, d2 - d1);
      malla.position.set((u1 + u2) / 2, (y1 + y2) / 2, centro);
    } else {
      malla.scale.set(d2 - d1, y2 - y1, u2 - u1);
      malla.position.set(centro, (y1 + y2) / 2, (u1 + u2) / 2);
    }
    malla.castShadow = sombras;
    malla.receiveShadow = true;
    grupo.add(malla);
    return malla;
  }

  // La cara que mira a la estancia lleva su pintura; el resto, color de canto.
  const caraInterior = tramo.eje === 'h' ? (signo > 0 ? 5 : 4) : (signo > 0 ? 1 : 0);
  const interior = Array(6).fill(canto);
  interior[caraInterior] = pintura;

  function macizo(u1, u2, y1, y2, inicio, fin) {
    pieza(u1, u2, y1, y2, -GROSOR_INTERIOR, 0, interior);
    if (tramo.exterior) {
      pieza(u1 - (inicio && tramo.esquinaA ? GROSOR_EXTERIOR : 0),
        u2 + (fin && tramo.esquinaB ? GROSOR_EXTERIOR : 0),
        y1 === 0 ? -LOSA : y1, y2, 0, GROSOR_EXTERIOR, canto);
    }
  }

  let cursor = tramo.a;
  for (const hueco of tramo.huecos) {
    const forma = HUECOS[hueco.tipo];
    macizo(cursor, hueco.a, 0, ALTURA_MUROS, cursor === tramo.a, false);
    if (forma.base > 0) macizo(hueco.a, hueco.b, 0, forma.base, false, false);
    else if (tramo.exterior) pieza(hueco.a, hueco.b, -LOSA, 0, 0, GROSOR_EXTERIOR, canto);
    macizo(hueco.a, hueco.b, forma.alto, ALTURA_MUROS, false, false);
    const fondo = tramo.exterior ? GROSOR_EXTERIOR : 0;
    const medio = (fondo - GROSOR_INTERIOR) / 2;
    if (forma.cristal) {
      const cristal = material('#bfe0ee', {
        transparent: true, opacity: 0.38, roughness: 0.15,
        emissive: '#9fd0e8', emissiveIntensity: 0.35,
      });
      const vidrio = pieza(hueco.a, hueco.b, forma.base, forma.alto, medio - 0.01, medio + 0.01, cristal, false);
      if (vidrio) vidrio.userData.cristal = true;
      if (detalle) {
        const marco = 0.05;
        const m1 = medio - 0.035;
        const m2 = medio + 0.035;
        pieza(hueco.a, hueco.b, forma.base, forma.base + marco, m1, m2, canto);
        pieza(hueco.a, hueco.b, forma.alto - marco, forma.alto, m1, m2, canto);
        pieza(hueco.a, hueco.a + marco, forma.base, forma.alto, m1, m2, canto);
        pieza(hueco.b - marco, hueco.b, forma.base, forma.alto, m1, m2, canto);
        const centro = (hueco.a + hueco.b) / 2;
        pieza(centro - marco / 2, centro + marco / 2, forma.base, forma.alto, m1, m2, canto);
      }
    } else if (forma.arco) {
      // Arco de paso: moldura blanca alrededor y ménsulas en las esquinas de arriba.
      const cara = -GROSOR_INTERIOR - 0.014;
      const m = 0.08;
      pieza(hueco.a - m, hueco.a, 0, forma.alto + m, cara, -GROSOR_INTERIOR, canto);
      pieza(hueco.b, hueco.b + m, 0, forma.alto + m, cara, -GROSOR_INTERIOR, canto);
      pieza(hueco.a, hueco.b, forma.alto, forma.alto + m, cara, -GROSOR_INTERIOR, canto);
      const k = Math.min(1, (hueco.b - hueco.a) / 1.3);
      if (forma.alto <= alturaMaxima) {
        // Ménsula de curva suave (antes eran tres escalones y de cerca parecían dientes de sierra).
        const r = 0.24 * k;
        const perfil = new THREE.Shape();
        perfil.moveTo(0, 0);
        perfil.lineTo(r, 0);
        perfil.quadraticCurveTo(r * 0.18, -r * 0.18, 0, -r);
        const forja = new THREE.ExtrudeGeometry(perfil, { depth: fondo - cara, bevelEnabled: false, curveSegments: 16 });
        const dosCaras = material(CANTO);
        dosCaras.side = THREE.DoubleSide;
        for (const [u, lado] of [[hueco.a, 1], [hueco.b, -1]]) {
          const mensula = new THREE.Mesh(forja, dosCaras);
          if (tramo.eje === 'h') {
            mensula.position.set(u, forma.alto, tramo.c + signo * cara);
            mensula.scale.set(lado, 1, signo);
          } else {
            mensula.rotation.y = -Math.PI / 2;
            mensula.position.set(tramo.c + signo * cara, forma.alto, u);
            mensula.scale.set(lado, 1, -signo);
          }
          mensula.castShadow = true;
          mensula.receiveShadow = true;
          grupo.add(mensula);
        }
      }
    } else {
      const clave = `puerta:${tramo.eje}:${tramo.c.toFixed(2)}:${hueco.a.toFixed(2)}`;
      if (detalle || !hojasEnCasa.has(clave)) {
        if (!detalle) hojasEnCasa.add(clave);
        grupo.add(construirHoja(tramo, hueco, forma, hueco.tipo, signo * medio, clave));
      }
    }
    cursor = hueco.b;
  }
  macizo(cursor, tramo.b, 0, ALTURA_MUROS, cursor === tramo.a, true);
  return grupo;
}

const hojasEnCasa = new Set();

// Hoja de puerta que gira sobre su bisagra. Se abre y se cierra al pulsarla.
function construirHoja(tramo, hueco, forma, tipo, desvio, clave) {
  const largo = hueco.b - hueco.a - 0.04;
  const alto = forma.alto - 0.02;
  const hoja = new THREE.Group();
  // Las puertas de madera llevan la veta en vertical.
  const deMadera = tipo === 'entrada' || tipo === 'puerta_madera';
  const parte = (color, ancho, altura, grosor, x, y, extra) => {
    const veta = deMadera && !extra?.metalness ? texturaVeta(altura > ancho) : null;
    const malla = new THREE.Mesh(caja, veta
      ? material(color, { ...extra, map: veta, bumpScale: 0.3 }) : material(color, extra));
    malla.scale.set(ancho, altura, grosor);
    malla.position.set(x, y + altura / 2, 0);
    malla.castShadow = !extra?.transparent;
    malla.receiveShadow = true;
    hoja.add(malla);
  };
  if (tipo === 'entrada') {
    parte(forma.hoja, largo, alto, 0.045, largo / 2, 0, { roughness: 0.6 });
  } else if (tipo === 'puerta_aluminio') {
    // Puerta de aluminio con dos cristales armados.
    const gris = forma.hoja;
    const metal = { metalness: 0.6, roughness: 0.4 };
    parte(gris, 0.06, alto, 0.04, 0.03, 0, metal);
    parte(gris, 0.06, alto, 0.04, largo - 0.03, 0, metal);
    parte(gris, largo - 0.12, 0.08, 0.04, largo / 2, 0, metal);
    parte(gris, largo - 0.12, 0.07, 0.04, largo / 2, 0.62, metal);
    parte(gris, largo - 0.12, 0.06, 0.04, largo / 2, alto - 0.06, metal);
    parte('#e6e2c8', largo - 0.12, alto - 0.14, 0.008, largo / 2, 0.08,
      { transparent: true, opacity: 0.6, roughness: 0.35 });
  } else if (tipo === 'puerta_madera') {
    // Puerta maciza de madera con dos cuarterones en relieve.
    parte(forma.hoja, largo, alto, 0.04, largo / 2, 0, { roughness: 0.65 });
    parte('#a97645', largo - 0.24, alto - 1.12, 0.055, largo / 2, 0.98, { roughness: 0.65 });
    parte('#a97645', largo - 0.24, 0.7, 0.055, largo / 2, 0.14, { roughness: 0.65 });
  } else {
    // Puerta blanca acristalada: dos cuarterones abajo y diez cristales arriba.
    const blanco = forma.hoja;
    const base = 0.5;
    const tope = alto - 0.1;
    parte(blanco, 0.09, alto, 0.04, 0.045, 0);
    parte(blanco, 0.09, alto, 0.04, largo - 0.045, 0);
    parte(blanco, largo - 0.18, 0.12, 0.04, largo / 2, 0);
    parte(blanco, largo - 0.18, 0.3, 0.02, largo / 2, 0.12);
    parte(blanco, largo - 0.18, 0.08, 0.04, largo / 2, base - 0.08);
    parte(blanco, largo - 0.18, 0.1, 0.04, largo / 2, tope);
    parte(blanco, 0.03, tope - base, 0.03, largo / 2, base);
    for (let i = 1; i < 5; i++) {
      parte(blanco, largo - 0.18, 0.03, 0.03, largo / 2, base + i * (tope - base) / 5 - 0.015);
    }
    parte('#7fa3c8', largo - 0.18, tope - base, 0.008, largo / 2, base,
      { transparent: true, opacity: 0.45, roughness: 0.2 });
  }
  parte('#3a3632', 0.03, 0.13, 0.08, largo - 0.05, 0.95, { roughness: 0.4, metalness: 0.5 });

  const bisagraEnB = hueco.bisagra === 'b';
  const sentido = bisagraEnB ? -1 : 1;
  const u = bisagraEnB ? hueco.b - 0.02 : hueco.a + 0.02;
  const eje = new THREE.Group();
  let cerrada;
  if (tramo.eje === 'h') {
    eje.position.set(u, 0, tramo.c + desvio);
    cerrada = sentido > 0 ? 0 : Math.PI;
  } else {
    eje.position.set(tramo.c + desvio, 0, u);
    cerrada = -sentido * Math.PI / 2;
  }
  // Se elige el sentido de giro que lleva la hoja hacia el lado donde abre.
  const lado = hueco.abre ?? 1;
  const haciaLado = (angulo) => (tramo.eje === 'h' ? -Math.sin(angulo) : Math.cos(angulo)) * lado > 0;
  const abierta = haciaLado(cerrada + 1.5) ? cerrada + 1.5 : cerrada - 1.5;
  eje.rotation.y = cerrada;
  eje.add(hoja);
  eje.userData.animacion = { propiedad: 'rotation.y', cerrado: cerrada, abierto: abierta, estado: 0, objetivo: 0, clave };
  return eje;
}

// Suelo de cada estancia: se guarda cada losa con su rectángulo para poder cambiarle el acabado.
export const suelos = new Map();
function ponerAcabado(arriba, r, suelo) {
  const clave = JSON.stringify(suelo);
  if (!texturas.has(clave)) texturas.set(clave, texturaSuelo(suelo));
  const base = texturas.get(clave);
  const [ancho, largo] = base.userData.metros;
  const textura = base.clone();
  textura.repeat.set((r.x2 - r.x1) / ancho, (r.z2 - r.z1) / largo);
  textura.offset.set(r.x1 / ancho, -r.z2 / largo);
  textura.needsUpdate = true;
  if (arriba.map) arriba.map.dispose();
  arriba.map = textura;
  arriba.needsUpdate = true;
}
export function cambiarSuelo(id, suelo) {
  for (const { arriba, r } of suelos.get(id)) ponerAcabado(arriba, r, suelo);
}
function construirSuelo(estancia) {
  const grupo = new THREE.Group();
  grupo.userData.suelo = estancia.id;
  if (!suelos.has(estancia.id)) suelos.set(estancia.id, []);
  const canto = material(CANTO);
  for (const r of estancia.rects) {
    const arriba = new THREE.MeshStandardMaterial({ roughness: 0.75 });
    ponerAcabado(arriba, r, estancia.suelo);
    suelos.get(estancia.id).push({ arriba, r });
    const losa = new THREE.Mesh(caja, [canto, canto, arriba, canto, canto, canto]);
    losa.scale.set(r.x2 - r.x1, LOSA, r.z2 - r.z1);
    losa.position.set((r.x1 + r.x2) / 2, -LOSA / 2, (r.z1 + r.z2) / 2);
    losa.receiveShadow = true;
    losa.castShadow = true;
    grupo.add(losa);
  }
  return grupo;
}

// modo 'casa': la estancia encaja con sus vecinas y los muros van recortados.
// modo 'sola': diorama independiente con muros completos y borde grueso.
export function construirEstancia(estancia, todas, modo) {
  const grupo = new THREE.Group();
  grupo.name = `${estancia.id}_${modo}`;
  grupo.add(construirSuelo(estancia));
  const vecinas = modo === 'casa' ? todas : [estancia];
  pinturaDe(estancia);
  const muros = [];
  for (const tramo of tramos(estancia, vecinas)) {
    const pared = construirTramo(tramo, estancia,
      modo === 'casa' ? ALTURA_CORTE : ALTURA_MUROS, modo === 'sola');
    muros.push(pared);
    grupo.add(pared);
  }
  grupo.userData.muros = muros;
  return grupo;
}

export function materialesDeCristal() {
  return [...materiales.values()].filter((m) => m.transparent);
}
