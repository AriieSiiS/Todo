import * as THREE from 'three';

function aleatorio(semilla) {
  let s = semilla;
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646; };
}

function matiz(hex, cantidad) {
  const c = new THREE.Color(hex);
  c.offsetHSL(0, 0, cantidad);
  return `#${c.getHexString()}`;
}

// Devuelve una textura que cubre `lado * 4` metros.
export function texturaBaldosa({ color, junta, lado }) {
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = 512;
  const g = lienzo.getContext('2d');
  const azar = aleatorio(7);
  g.fillStyle = junta;
  g.fillRect(0, 0, 512, 512);
  for (let i = 0; i < 4; i++) {
    for (let j = 0; j < 4; j++) {
      g.fillStyle = matiz(color, (azar() - 0.5) * 0.022);
      g.fillRect(i * 128 + 2, j * 128 + 2, 124, 124);
    }
  }
  const textura = new THREE.CanvasTexture(lienzo);
  textura.colorSpace = THREE.SRGBColorSpace;
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.anisotropy = 8;
  textura.userData.metros = lado * 4;
  return textura;
}

// Tarima: tablas a lo largo de X con las juntas a tresbolillo. Cubre 8 tablas de ancho y 16 de largo.
function texturaMadera({ color, lado }) {
  const lienzo = document.createElement('canvas');
  lienzo.width = 1024;
  lienzo.height = 512;
  const g = lienzo.getContext('2d');
  const azar = aleatorio(23);
  for (let fila = 0; fila < 8; fila++) {
    const desfase = Math.floor(azar() * 512);
    for (let tabla = -1; tabla < 2; tabla++) {
      const x = tabla * 512 + desfase;
      g.fillStyle = matiz(color, (azar() - 0.5) * 0.07);
      g.fillRect(x, fila * 64, 512, 64);
      // Vetas finas a lo largo de la tabla.
      for (let veta = 0; veta < 9; veta++) {
        g.fillStyle = `rgba(40, 24, 10, ${0.03 + azar() * 0.06})`;
        g.fillRect(x, fila * 64 + azar() * 62, 512, 1 + azar() * 1.5);
      }
      g.fillStyle = 'rgba(30, 18, 8, 0.5)';
      g.fillRect(x, fila * 64, 2, 64);
    }
    g.fillStyle = 'rgba(30, 18, 8, 0.45)';
    g.fillRect(0, fila * 64, 1024, 1.5);
  }
  return [lienzo, [lado * 16, lado * 8]];
}

// Suelo continuo (hormigón, moqueta): color con un grano suave.
function texturaLisa({ color, grano = 0.03 }) {
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = 256;
  const g = lienzo.getContext('2d');
  const azar = aleatorio(41);
  g.fillStyle = color;
  g.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 9000; i++) {
    g.fillStyle = matiz(color, (azar() - 0.5) * grano * 2);
    g.fillRect(azar() * 256, azar() * 256, 2, 2);
  }
  return [lienzo, [1.2, 1.2]];
}

// Textura de suelo según su tipo; `userData.metros` dice cuántos metros cubre en X y en Z.
export function texturaSuelo(suelo) {
  if (suelo.tipo === 'baldosa') {
    const textura = texturaBaldosa(suelo);
    textura.userData.metros = [suelo.lado * 4, suelo.lado * 4];
    return textura;
  }
  const [lienzo, metros] = suelo.tipo === 'madera' ? texturaMadera(suelo) : texturaLisa(suelo);
  const textura = new THREE.CanvasTexture(lienzo);
  textura.colorSpace = THREE.SRGBColorSpace;
  textura.wrapS = textura.wrapT = THREE.RepeatWrapping;
  textura.anisotropy = 8;
  textura.userData.metros = metros;
  return textura;
}
