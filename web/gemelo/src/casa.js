// Datos del piso. Las coordenadas vienen del plano fotografiado (en píxeles)
// y se pasan a metros con la habitación C1+C2 como referencia (4,31 m de ancho).
// X = izquierda/derecha del plano, Z = arriba/abajo del plano, Y = altura.
const ESCALA = 330 / 4.31;
const mx = (px) => (px - 150) / ESCALA;
const mz = (px) => (px - 210) / ESCALA;
const rect = (x1, y1, x2, y2) => ({ x1: mx(x1), z1: mz(y1), x2: mx(x2), z2: mz(y2) });

export const ALTURA_MUROS = 3.1;

const SUELO_OSCURO = { tipo: 'baldosa', color: '#5b5f62', junta: '#404346', lado: 0.45 };
const SUELO_BANO = { tipo: 'baldosa', color: '#d6c28e', junta: '#a8966a', lado: 0.33 };
const SUELO_PATIO = { tipo: 'baldosa', color: '#8a4a3a', junta: '#5e3026', lado: 0.2 };
const SUELO_COCINA = { tipo: 'baldosa', color: '#e2dacb', junta: '#bdb4a3', lado: 0.33 };

// vista: desde dónde mira la cámara por defecto (dirección en el plano).
export const ESTANCIAS = [
  { id: 'recibidor', nombre: 'Recibidor', pared: '#c24a70', suelo: SUELO_OSCURO, vista: [1, 1],
    rects: [rect(150, 708, 280, 890)] },
  { id: 'sala', nombre: 'Sala', pared: '#d6c3a8', suelo: SUELO_OSCURO, vista: [1, 1],
    rects: [rect(150, 440, 232, 708), rect(280, 708, 512, 890), rect(255, 890, 512, 1037)] },
  { id: 'salon', nombre: 'Salón', pared: '#c4bfd6', suelo: SUELO_OSCURO, vista: [1, -1],
    rects: [rect(255, 1037, 512, 1290)] },
  { id: 'cocina', nombre: 'Cocina', pared: '#ece8de', suelo: SUELO_COCINA, vista: [-1, -1],
    rects: [rect(232, 440, 397, 708)] },
  { id: 'comedor', nombre: 'Comedor', pared: '#cfdcc0', suelo: SUELO_OSCURO, vista: [-1, -1],
    rects: [rect(150, 210, 505, 440)] },
  { id: 'bano', nombre: 'Baño', pared: '#dccdb2', suelo: SUELO_BANO, vista: [1, -1],
    rects: [rect(632, 440, 845, 708)] },
  { id: 'pasillo', nombre: 'Pasillo', pared: '#b9a98c', suelo: SUELO_OSCURO, vista: [-1, -1],
    rects: [rect(765, 708, 845, 945), rect(512, 945, 845, 1037)] },
  { id: 'dormitorio_a', nombre: 'Dormitorio A', pared: '#b4bfae', suelo: SUELO_OSCURO, vista: [-1, 1],
    rects: [rect(505, 210, 845, 440)] },
  { id: 'dormitorio_b', nombre: 'Dormitorio B', pared: '#bdb3c2', suelo: SUELO_OSCURO, vista: [-1, -1],
    rects: [rect(512, 708, 765, 945)] },
  { id: 'c1', nombre: 'Habitación C1', pared: '#7e9383', suelo: SUELO_OSCURO, vista: [1, -1],
    rects: [rect(512, 1037, 680, 1355)] },
  { id: 'c2', nombre: 'Mi dormitorio', pared: '#a9cdbf', suelo: SUELO_OSCURO, vista: [1, 1],
    rects: [rect(680, 1037, 845, 1355)] },
  { id: 'patio', nombre: 'Patio', pared: '#e6dabf', suelo: SUELO_PATIO, vista: [-1, 1],
    rects: [rect(397, 440, 632, 708)] },
];

// Huecos: [desde, hasta, tipo, opciones]. En puertas, `bisagra` ('a' o 'b') dice en qué
// extremo gira y `abre` (1 o -1) hacia qué lado del muro se abre.
// Tipos de hueco: Tipos: puerta, entrada, ventana, ventanal, ventana_alta.
const h = (x1, y1, x2, y2, huecos = []) => ({ eje: 'h', c: mz(y1), a: mx(x1), b: mx(x2),
  huecos: huecos.map(([d, e, tipo, opciones]) => ({ a: mx(d), b: mx(e), tipo, ...opciones })) });
const v = (x1, y1, x2, y2, huecos = []) => ({ eje: 'v', c: mx(x1), a: mz(y1), b: mz(y2),
  huecos: huecos.map(([d, e, tipo, opciones]) => ({ a: mz(d), b: mz(e), tipo, ...opciones })) });

export const MUROS = [
  h(150, 210, 845, 210, [[280, 385, 'ventana'], [610, 720, 'ventana']]),   // fachada superior
  v(845, 210, 845, 1355),                                                   // fachada derecha
  v(150, 210, 150, 890),                                                    // medianera izquierda
  h(150, 890, 280, 890, [[170, 240, 'entrada']]),                           // puerta de entrada
  v(255, 890, 255, 1290),                                                   // caja de escalera
  h(255, 1290, 512, 1290, [[300, 420, 'ventanal']]),                        // salón, balcón
  h(512, 1355, 845, 1355, [[592, 671, 'ventana'], [689, 768, 'ventana']]),  // fachada inferior
  v(505, 210, 505, 440),                                                    // comedor / dormitorio A
  h(232, 440, 845, 440, [[772, 835, 'puerta_madera']]),                            // pared lisa del patio y baño
  v(232, 440, 232, 708, [[460, 523, 'puerta']]),                            // cocina
  h(150, 708, 845, 708, [[186, 228, 'arco'], [420, 500, 'ventana'], [530, 615, 'ventana'], [772, 835, 'puerta_madera', { bisagra: 'b', abre: -1 }]]),
  v(397, 440, 397, 708, [[460, 523, 'puerta_aluminio'], [540, 640, 'ventana']]),                           // cocina / patio
  v(632, 440, 632, 708, [[545, 625, 'ventana']]),                      // baño / patio
  v(512, 708, 512, 1355, [[950, 1032, 'arco']]),                            // dormitorio B, arco al pasillo y salón / C1
  v(280, 708, 280, 890, [[746, 850, 'arco']]),                              // arco entre el recibidor y la sala
  h(512, 945, 765, 945, [[690, 753, 'puerta']]),
  v(765, 708, 765, 945),
  h(255, 1037, 845, 1037, [[290, 433, 'arco'], [525, 588, 'puerta'], [772, 835, 'puerta', { bisagra: 'b', abre: -1 }]]),    // salón abierto, C1 y C2
  v(680, 1037, 680, 1355),                                                  // muro añadido
];

export const HUECOS = {
  puerta: { base: 0, alto: 2.05, hoja: '#e9e2d3' },
  puerta_madera: { base: 0, alto: 2.05, hoja: '#9a6a3c' },
  puerta_aluminio: { base: 0, alto: 2.05, hoja: '#b9bcc0' },
  arco: { base: 0, alto: 2.2, arco: true },
  entrada: { base: 0, alto: 2.1, hoja: '#6b4a32' },
  ventana: { base: 0.9, alto: 2.25, cristal: true },
  ventanal: { base: 0, alto: 2.25, cristal: true },
  ventana_alta: { base: 1.3, alto: 2.0, cristal: true },
};

// Interior libre de mi dormitorio (C2), descontando el grosor de los muros.
const C2 = { x1: mx(680) + 0.07, x2: mx(845) - 0.07, z1: mz(1037) + 0.07, z2: mz(1355) - 0.07 };

// Interior libre del salón (abierto a la sala por arriba).
const SALON = { x1: mx(255) + 0.07, x2: mx(512) - 0.07, z1: mz(1037) + 0.07, z2: mz(1290) - 0.07 };

// Interior libre del baño.
const BANO = { x1: mx(632) + 0.07, x2: mx(845) - 0.07, z1: mz(440) + 0.07, z2: mz(708) - 0.07 };

// Recibidor: pared oeste (junto a la puerta de la calle), pared norte y pared este.
const REC = { x1: mx(150) + 0.07, xa: mx(280), x2: mx(512) - 0.07, zn: mz(708) + 0.07, zs: mz(890) - 0.07,
  xo: mx(255) + 0.07, zsalon: mz(1037) - 0.07 };

// Interior libre de la cocina.
const COCINA = { x1: mx(232) + 0.07, x2: mx(397) - 0.07, z1: mz(440) + 0.07, z2: mz(708) - 0.07 };

// Interior libre del patio y del comedor.
const PATIO = { x1: mx(397) + 0.07, x2: mx(632) - 0.07, z1: mz(440) + 0.07, z2: mz(708) - 0.07 };
const COMEDOR = { x1: mx(150) + 0.07, x2: mx(505) - 0.07, z1: mz(210) + 0.07, z2: mz(440) - 0.07 };
const MESA = { x: 2.0, z: 1.38 };

// Objetos colocables. x y z son el centro de la huella; giro en grados (0 = frente hacia abajo del plano).
export const OBJETOS = [
  { id: 'c2_armario', tipo: 'armario', estancia: 'c2', x: C2.x1 + 0.30, z: C2.z1 + 0.72, giro: 90 },
  { id: 'c2_libreria', tipo: 'libreria', estancia: 'c2', x: C2.x1 + 0.14, z: C2.z1 + 1.725, giro: 90 },
  { id: 'c2_vitrina', tipo: 'vitrina', estancia: 'c2', x: C2.x1 + 0.15, z: C2.z1 + 2.43, giro: 90 },
  { id: 'c2_mesa', tipo: 'mesa', estancia: 'c2', x: C2.x1 + 0.75, z: C2.z2 - 0.37, giro: 180 },
  // Escritorio: pantallas, torre, teclado, ratón y mando; corcho en la pared de la derecha; libros en el estante.
  { id: 'c2_alfombrilla', tipo: 'alfombrilla', estancia: 'c2', x: C2.x1 + 0.55, z: C2.z2 - 0.52, giro: 180 },
  { id: 'c2_torre', tipo: 'torre_pc', estancia: 'c2', x: C2.x1 + 0.2, z: C2.z2 - 0.3, giro: 180 },
  { id: 'c2_monitor', tipo: 'monitor_principal', estancia: 'c2', x: C2.x1 + 0.68, z: C2.z2 - 0.2, giro: 180 },
  { id: 'c2_monitor_asus', tipo: 'monitor_asus', estancia: 'c2', x: C2.x1 + 1.18, z: C2.z2 - 0.2, giro: 180 },
  { id: 'c2_teclado', tipo: 'teclado', estancia: 'c2', x: C2.x1 + 0.7, z: C2.z2 - 0.52, giro: 180 },
  { id: 'c2_raton', tipo: 'raton', estancia: 'c2', x: C2.x1 + 0.34, z: C2.z2 - 0.5, giro: 180 },
  { id: 'c2_mando', tipo: 'mando_ps5', estancia: 'c2', x: C2.x1 + 1.3, z: C2.z2 - 0.55, giro: 180 },
  { id: 'c2_corcho', tipo: 'tablero_corcho', estancia: 'c2', x: C2.x1 + 0.016, z: C2.z2 - 0.6, y: 1.3, giro: 90 },
  { id: 'c2_dune_1', tipo: 'libro_dune', estancia: 'c2', x: C2.x2 - 0.14, z: C2.z1 + 2.86, giro: 270, nivel: 4 },
  { id: 'c2_dune_2', tipo: 'libro_mesias_dune', estancia: 'c2', x: C2.x2 - 0.14, z: C2.z1 + 2.822, giro: 270, nivel: 4 },
  { id: 'c2_dune_3', tipo: 'libro_hijos_dune', estancia: 'c2', x: C2.x2 - 0.14, z: C2.z1 + 2.787, giro: 270, nivel: 4 },
  { id: 'c2_danza', tipo: 'libro_danza_dragones', estancia: 'c2', x: C2.x2 - 0.14, z: C2.z1 + 2.75, giro: 270, nivel: 5 },
  { id: 'c2_sofa', tipo: 'sofa', estancia: 'c2', x: C2.x2 - 0.475, z: C2.z1 + 1.3, giro: 270 },
  { id: 'cocina_esquina', tipo: 'modulo_esquina', estancia: 'cocina', x: COCINA.x2 - 0.31, z: COCINA.z2 - 0.31, giro: 270 },
  { id: 'cocina_fregadero', tipo: 'modulo_fregadero', estancia: 'cocina', x: COCINA.x2 - 0.31, z: COCINA.z2 - 0.97, giro: 270 },
  { id: 'cocina_lavavajillas', tipo: 'lavavajillas', estancia: 'cocina', x: COCINA.x2 - 0.31, z: COCINA.z2 - 1.545, giro: 270 },
  { id: 'cocina_placa', tipo: 'modulo_placa', estancia: 'cocina', x: COCINA.x2 - 0.31, z: COCINA.z2 - 2.07, giro: 270 },
  { id: 'cocina_campana', tipo: 'campana', estancia: 'cocina', x: COCINA.x2 - 0.175, z: COCINA.z2 - 2.07, y: 1.45, giro: 270 },
  { id: 'cocina_bajo', tipo: 'modulo_bajo', estancia: 'cocina', x: COCINA.x2 - 0.77, z: COCINA.z2 - 0.31, giro: 180 },
  { id: 'cocina_alto', tipo: 'mueble_alto', estancia: 'cocina', x: COCINA.x2 - 0.62, z: COCINA.z2 - 0.175, y: 1.5, giro: 180 },
  { id: 'cocina_columna', tipo: 'columna_horno', estancia: 'cocina', x: COCINA.x2 - 1.195, z: COCINA.z2 - 0.3, giro: 180 },
  { id: 'cocina_frigorifico', tipo: 'frigorifico', estancia: 'cocina', x: COCINA.x2 - 1.745, z: COCINA.z2 - 0.31, giro: 180 },
  { id: 'cocina_alto_frigorifico', tipo: 'mueble_alto', estancia: 'cocina', x: COCINA.x2 - 1.72, z: COCINA.z2 - 0.175, y: 1.88, giro: 180 },
  { id: 'cocina_estanteria', tipo: 'estanteria_cocina', estancia: 'cocina', x: COCINA.x1 + 0.2, z: COCINA.z1 + 1.9, giro: 90 },
  { id: 'cocina_alacena', tipo: 'alacena', estancia: 'cocina', x: COCINA.x1 + 0.85, z: COCINA.z1 + 0.225, giro: 0 },
  { id: 'cocina_carrito', tipo: 'carrito_pino', estancia: 'cocina', x: COCINA.x1 + 1.6, z: COCINA.z1 + 0.2, giro: 0 },
  { id: 'rec_zapatero', tipo: 'zapatero', estancia: 'recibidor', x: REC.x1 + 0.13, z: REC.zs - 0.36, giro: 90 },
  { id: 'rec_aparador', tipo: 'aparador', estancia: 'recibidor', x: REC.x1 + 0.2, z: REC.zs - 1.46, giro: 90 },
  { id: 'rec_espejo', tipo: 'espejo_alto', estancia: 'recibidor', x: REC.x1 + 0.03, z: REC.zs - 1.46, y: 1.05, giro: 90 },
  { id: 'rec_ajedrez', tipo: 'ajedrez', estancia: 'recibidor', x: REC.x1 + 0.2, z: REC.zs - 1.46, giro: 90 },
  { id: 'rec_banco', tipo: 'banco_zapatero', estancia: 'recibidor', x: REC.xa - 0.07 - 0.3, z: REC.zn + 0.175, giro: 0 },
  { id: 'rec_perchero', tipo: 'perchero', estancia: 'sala', x: REC.xa + 0.07 + 0.3, z: REC.zn + 0.175, giro: 0 },
  { id: 'sala_sillon_1', tipo: 'sillon_clasico', estancia: 'sala', x: REC.xa + 0.07 + 1.05, z: REC.zn + 0.44, giro: 0 },
  { id: 'sala_sillon_2', tipo: 'sillon_clasico', estancia: 'sala', x: REC.xo + 0.44, z: REC.zsalon - 1.5, giro: 90 },
  { id: 'sala_mesita', tipo: 'mesita_redonda', estancia: 'sala', x: REC.xo + 0.24, z: REC.zsalon - 0.8, giro: 90 },
  { id: 'sala_dispensador', tipo: 'dispensador_agua', estancia: 'sala', x: REC.xo + 0.18, z: REC.zsalon - 0.25, giro: 90 },
  { id: 'rec_cajonera', tipo: 'cajonera', estancia: 'sala', x: REC.x2 - 0.25, z: REC.zn + 0.18, giro: 270 },
  { id: 'rec_sofa', tipo: 'sofa_clasico', estancia: 'sala', x: REC.x2 - 0.4, z: REC.zn + 1.4, giro: 270 },
  { id: 'bano_ducha', tipo: 'ducha', estancia: 'bano', x: BANO.x1 + 0.85, z: BANO.z1 + 0.45, giro: 0 },
  { id: 'bano_inodoro', tipo: 'inodoro', estancia: 'bano', x: BANO.x1 + 0.34, z: BANO.z1 + 1.45, giro: 90 },
  { id: 'bano_bide', tipo: 'bide', estancia: 'bano', x: BANO.x1 + 0.29, z: BANO.z1 + 2.15, giro: 90 },
  { id: 'bano_armario', tipo: 'armario_bano', estancia: 'bano', x: BANO.x1 + 0.75, z: BANO.z2 - 0.45, giro: 180 },
  { id: 'bano_altillo', tipo: 'altillo', estancia: 'bano', x: BANO.x1 + 0.75, z: BANO.z2 - 0.45, y: 2.35, giro: 180 },
  { id: 'bano_lavabo', tipo: 'lavabo_doble', estancia: 'bano', x: BANO.x2 - 0.28, z: BANO.z1 + 1.7, giro: 270 },
  { id: 'bano_espejo', tipo: 'espejo', estancia: 'bano', x: BANO.x2 - 0.03, z: BANO.z1 + 1.7, y: 1.15, giro: 270 },
  { id: 'salon_libreria', tipo: 'libreria_salon', estancia: 'salon', x: SALON.x1 + 0.225, z: SALON.z1 + 0.35, giro: 90 },
  { id: 'salon_carrito', tipo: 'carrito', estancia: 'salon', x: SALON.x1 + 0.7, z: SALON.z1 + 0.3, giro: 90 },
  { id: 'salon_sofa', tipo: 'sofa_chaise', estancia: 'salon', x: SALON.x1 + 0.475, z: SALON.z2 - 1.45, giro: 90 },
  { id: 'salon_rinconera', tipo: 'rinconera', estancia: 'salon', x: SALON.x1 + 0.21, z: SALON.z2 - 0.21, giro: 90 },
  { id: 'salon_sillon', tipo: 'sillon', estancia: 'salon', x: SALON.x1 + 1.38, z: SALON.z2 - 0.36, giro: 180 },
  { id: 'salon_mesa', tipo: 'mesa_centro', estancia: 'salon', x: SALON.x1 + 1.9, z: SALON.z2 - 1.35, giro: 90 },
  { id: 'salon_vitrina_alta', tipo: 'vitrina_blanca_alta', estancia: 'salon', x: SALON.x2 - 0.185, z: SALON.z1 + 0.7, giro: 270 },
  { id: 'salon_mueble_tv', tipo: 'mueble_tv', estancia: 'salon', x: SALON.x2 - 0.21, z: SALON.z1 + 1.7, giro: 270 },
  { id: 'salon_tele', tipo: 'tele', estancia: 'salon', x: SALON.x2 - 0.2, z: SALON.z1 + 1.7, y: 0.4, giro: 270 },
  { id: 'salon_balda', tipo: 'balda_pared', estancia: 'salon', x: SALON.x2 - 0.1, z: SALON.z1 + 1.7, y: 1.45, giro: 270 },
  { id: 'salon_vitrina_baja', tipo: 'vitrina_blanca_baja', estancia: 'salon', x: SALON.x2 - 0.185, z: SALON.z1 + 2.8, giro: 270 },
  { id: 'pasillo_expositor', tipo: 'expositor', estancia: 'pasillo', x: mx(680), z: mz(1037) - 0.07 - 0.16, giro: 180 },
  { id: 'pasillo_katana', tipo: 'katana', estancia: 'pasillo', x: mx(680), z: mz(1037) - 0.07 - 0.16, giro: 180 },
  { id: 'cocina_estante', tipo: 'estante_encimera', estancia: 'cocina', x: COCINA.x2 - 0.15, z: COCINA.z2 - 1.545, giro: 270 },
  // Patio.
  { id: 'patio_arcon', tipo: 'arcon_congelador', estancia: 'patio', x: PATIO.x1 + 1.0, z: PATIO.z1 + 0.29, giro: 0 },
  { id: 'patio_tendedero', tipo: 'tendedero_pared', estancia: 'patio', x: PATIO.x1 + 1.35, z: PATIO.z1 + 0.26, y: 1.75, giro: 0 },
  { id: 'patio_armario', tipo: 'armario_patio', estancia: 'patio', x: PATIO.x2 - 0.26, z: PATIO.z1 + 0.52, giro: 270 },
  { id: 'patio_pila', tipo: 'pila_lavadero', estancia: 'patio', x: PATIO.x2 - 0.27, z: PATIO.z1 + 1.4, giro: 270 },
  { id: 'patio_resina', tipo: 'armario_resina', estancia: 'patio', x: PATIO.x2 - 0.21, z: PATIO.z1 + 2.15, giro: 270 },
  { id: 'patio_calentador', tipo: 'calentador', estancia: 'patio', x: PATIO.x2 - 0.12, z: PATIO.z2 - 0.4, y: 1.5, giro: 270 },
  { id: 'patio_lavadora', tipo: 'lavadora_superior', estancia: 'patio', x: PATIO.x1 + 0.32, z: PATIO.z1 + 1.75, giro: 90 },
  { id: 'patio_bombona', tipo: 'bombona', estancia: 'patio', x: PATIO.x1 + 0.2, z: PATIO.z1 + 2.4, giro: 0 },
  { id: 'patio_cubo', tipo: 'cubo_fregona', estancia: 'patio', x: PATIO.x1 + 0.45, z: PATIO.z1 + 2.85, giro: 90 },
  { id: 'patio_bajante', tipo: 'bajante', estancia: 'patio', x: PATIO.x1 + 0.09, z: PATIO.z2 - 0.09, giro: 0 },
  { id: 'patio_basura', tipo: 'cubo_basura', estancia: 'patio', x: PATIO.x1 + 1.5, z: PATIO.z1 + 1.9, giro: 0 },
  // Comedor.
  { id: 'comedor_vitrina', tipo: 'vitrina_comedor', estancia: 'comedor', x: COMEDOR.x2 - 0.25, z: (COMEDOR.z1 + COMEDOR.z2) / 2, giro: 270 },
  { id: 'comedor_persiana', tipo: 'mueble_persiana', estancia: 'comedor', x: COMEDOR.x2 - 0.75, z: COMEDOR.z2 - 0.2, giro: 180 },
  { id: 'comedor_aparador', tipo: 'aparador_comedor', estancia: 'comedor', x: COMEDOR.x2 - 2.08, z: COMEDOR.z2 - 0.25, giro: 180 },
  { id: 'comedor_mesa', tipo: 'mesa_comedor', estancia: 'comedor', x: MESA.x, z: MESA.z, giro: 0 },
  { id: 'comedor_silla_1', tipo: 'silla_comedor', estancia: 'comedor', x: MESA.x - 0.4, z: MESA.z - 0.75, giro: 0 },
  { id: 'comedor_silla_2', tipo: 'silla_comedor', estancia: 'comedor', x: MESA.x + 0.4, z: MESA.z - 0.75, giro: 0 },
  { id: 'comedor_silla_3', tipo: 'silla_comedor', estancia: 'comedor', x: MESA.x + 0.4, z: MESA.z + 0.75, giro: 180 },
  { id: 'comedor_silla_4', tipo: 'silla_comedor', estancia: 'comedor', x: MESA.x - 1.08, z: MESA.z, giro: 90 },
  { id: 'comedor_silla_5', tipo: 'silla_comedor', estancia: 'comedor', x: MESA.x + 1.08, z: MESA.z, giro: 270 },
  { id: 'comedor_silla_metal', tipo: 'silla_metal', estancia: 'comedor', x: MESA.x - 0.4, z: MESA.z + 0.75, giro: 180 },
  // Lámparas de techo.
  { id: 'c2_lampara', tipo: 'lampara_mimbre', estancia: 'c2', x: (C2.x1 + C2.x2) / 2, z: (C2.z1 + C2.z2) / 2, y: ALTURA_MUROS - 1.05, giro: 0 },
  { id: 'rec_lampara', tipo: 'lampara_cristal', estancia: 'recibidor', x: (REC.x1 + REC.xa) / 2, z: (REC.zn + REC.zs) / 2, y: ALTURA_MUROS - 1.05, giro: 0 },
  { id: 'sala_lampara', tipo: 'lampara_cristal_grande', estancia: 'sala', x: (REC.xa + REC.x2) / 2, z: (REC.zn + REC.zs) / 2, y: ALTURA_MUROS - 1.0, giro: 0 },
  { id: 'salon_lampara', tipo: 'lampara_globo', estancia: 'salon', x: (SALON.x1 + SALON.x2) / 2, z: (SALON.z1 + SALON.z2) / 2, y: ALTURA_MUROS - 1.1, giro: 0 },
  { id: 'comedor_lampara', tipo: 'lampara_globo', estancia: 'comedor', x: MESA.x, z: MESA.z, y: ALTURA_MUROS - 1.1, giro: 0 },
  // Guardados para colocar donde se quiera.
  { id: 'nuevo_lampara_rosquilla', tipo: 'lampara_rosquilla', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true },
  { id: 'nuevo_lampara_bola', tipo: 'lampara_bola', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true },
  // Camas individuales: Ale las recoloca a mano.
  { id: 'db_cama', tipo: 'cama_individual', estancia: 'dormitorio_b', x: mx(638), z: mz(826), giro: 0 },
  { id: 'c1_cama', tipo: 'cama_individual', estancia: 'c1', x: mx(596), z: mz(1196), giro: 0 },
  { id: 'nuevo_barra_sonido', tipo: 'barra_sonido', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true },
  { id: 'nuevo_subwoofer', tipo: 'subwoofer', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true },
  { id: 'nuevo_altavoz_1', tipo: 'altavoz_trasero', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true, nombre: 'Altavoz trasero izquierdo' },
  { id: 'nuevo_altavoz_2', tipo: 'altavoz_trasero', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.4, giro: 0, pendiente: true, nombre: 'Altavoz trasero derecho' },
  { id: 'nuevo_freidora', tipo: 'freidora_aire', estancia: 'cocina', x: COCINA.x1 + 1.0, z: COCINA.z1 + 1.5, giro: 0, pendiente: true },
  { id: 'nuevo_cafetera', tipo: 'cafetera', estancia: 'cocina', x: COCINA.x1 + 1.0, z: COCINA.z1 + 1.5, giro: 0, pendiente: true },
  // Comprados, pendientes de llegar: salen en el catálogo como «Por colocar».
  { id: 'nuevo_vitrina_illa', tipo: 'vitrina_illa', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.2, giro: 0, pendiente: true },
  { id: 'nuevo_mesa_elevable', tipo: 'mesa_elevable', estancia: 'salon', x: SALON.x1 + 1.6, z: SALON.z1 + 1.6, giro: 0, pendiente: true },
  { id: 'c2_estante', tipo: 'estante_zigzag', estancia: 'c2', x: C2.x2 - 0.14, z: C2.z1 + 2.75, giro: 270 },
];

// Interruptores de pared. `mira` es hacia dónde da la cara (dirección en el plano).
export const INTERRUPTORES = [
  { id: 'luz_bano', estancia: 'bano', x: BANO.x1 + 1.7, y: 1.1, z: BANO.z2 - 0.45, mira: [1, 0] },
  // Salón: en el trozo de pared entre el arco de la sala y la vitrina.
  { id: 'luz_salon', estancia: 'salon', x: mx(433) + 0.3, y: 1.1, z: SALON.z1, mira: [0, 1] },
  { id: 'luz_c2', estancia: 'c2', x: mx(772) - 0.16, y: 1.1, z: C2.z1, mira: [0, 1] },
];

// Trozos de pared de obra dentro de una estancia (no se mueven).
export const MACIZOS = [
  // Pilar entre el armario empotrado del baño y la puerta del pasillo, igual que el de la ducha.
  { estancia: 'bano', x1: BANO.x1 + 1.5, x2: BANO.x1 + 1.7, z1: BANO.z2 - 0.9, z2: BANO.z2, alto: ALTURA_MUROS },
];
