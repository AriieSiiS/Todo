part of 'wrapped_diapositivas.dart';

// ============================================================ adivina

/// Pregunta con tres portadas: se elige una y se revela la respuesta.
typedef _Pregunta = ({
  String pregunta,
  List<LibraryItem> opciones,
  int correcta,
  String detalle,
});

/// Orden estable de las opciones para que vídeo e imágenes coincidan.
List<LibraryItem> _mezclar(List<LibraryItem> obras, int semilla) =>
    [...obras]..shuffle(math.Random(semilla));

_Pregunta? _preguntaDe(ResumenObras r) {
  List<LibraryItem>? opciones;
  LibraryItem? correcta;
  var pregunta = '';
  var detalle = '';
  switch (r) {
    case ResumenLibros l:
      final orden = l.paginasPorLibro.entries.toList()
        ..sort((a, b) => b.value.compareTo(a.value));
      if (orden.length < 3) return null;
      correcta = orden.first.key;
      opciones = [for (final e in orden.take(3)) e.key];
      pregunta = '¿Cuál fue tu libro más largo?';
      detalle = '${miles(orden.first.value)} páginas';
    case ResumenPantalla p:
      final orden = [
        for (final o in p.peliculas)
          if (p.minutos[o]?.estimado == false) o
      ]..sort((a, b) => p.minutos[b]!.minutos.compareTo(p.minutos[a]!.minutos));
      if (orden.length < 3) return null;
      correcta = orden.first;
      opciones = orden.take(3).toList();
      pregunta = '¿Cuál fue la película más larga que viste?';
      detalle = duracionLarga(p.minutos[correcta]!.minutos * 60);
    case ResumenJuegos j:
      if (j.porLogros.length < 3) return null;
      correcta = j.porLogros.first.juego;
      opciones = [for (final e in j.porLogros.take(3)) e.juego];
      pregunta = '¿Con qué juego conseguiste más logros?';
      detalle = '${j.porLogros.first.delAno} logros este año';
    case ResumenGeneral g:
      if (g.terminados.length < 3) return null;
      correcta = g.terminados.first;
      opciones = g.terminados.take(3).toList();
      pregunta = '¿Qué fue lo primero que terminaste en ${g.year}?';
      detalle = 'el ${fechaLarga(correcta.completedDate!.toLocal())}';
  }
  if (opciones == null || correcta == null) return null;
  final mezcladas = _mezclar(opciones, r.year * 31 + opciones.length);
  return (
    pregunta: pregunta,
    opciones: mezcladas,
    correcta: mezcladas.indexOf(correcta),
    detalle: detalle,
  );
}

class _Adivina extends StatefulWidget {
  const _Adivina({required this.r, required this.t, required this.p});
  final ResumenObras r;
  final double t;
  final _Pregunta p;

  @override
  State<_Adivina> createState() => _AdivinaState();
}

class _AdivinaState extends State<_Adivina> {
  int? _elegida;

  @override
  Widget build(BuildContext context) {
    final t = widget.t;
    final p = widget.p;
    // Sin respuesta, se revela sola a mitad de la diapositiva (y en el vídeo).
    final revelar = _elegida != null ? 1.0 : tramo(t, .62, .74);
    final acierto = _elegida == p.correcta;
    final correcta = p.opciones[p.correcta];
    return _Marco(
        r: widget.r,
        alineacion: CrossAxisAlignment.center,
        children: [
          _etiqueta(t, 0, '¿A que no lo adivinas?'),
          const SizedBox(height: 8),
          _titular(t, .04, p.pregunta, size: 30, align: TextAlign.center),
          const SizedBox(height: 6),
          Aparece(
            t: t,
            desde: .14,
            child: Opacity(
              opacity: 1 - revelar,
              child: Text('Toca una portada',
                  style:
                      TipografiaWrapped.texto(size: 13, color: Colors.white60)),
            ),
          ),
          Expanded(
            child: LayoutBuilder(builder: (context, caja) {
              // Se descuenta el borde de 3 px de cada portada.
              final ancho = math.min((caja.maxWidth - 2 * 12) / 3 - 6,
                  (caja.maxHeight - 46) / 1.5);
              return Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  for (var i = 0; i < p.opciones.length; i++) ...[
                    if (i > 0) const SizedBox(width: 12),
                    Aparece(
                      t: t,
                      desde: .16 + i * .06,
                      dy: 40,
                      escala: .85,
                      child: GestureDetector(
                        onTap: _elegida == null
                            ? () => setState(() => _elegida = i)
                            : null,
                        child: _OpcionAdivina(
                          obra: p.opciones[i],
                          ancho: ancho,
                          letra: String.fromCharCode(65 + i),
                          revelar: revelar,
                          correcta: i == p.correcta,
                          elegida: i == _elegida,
                          t: t,
                        ),
                      ),
                    ),
                  ],
                ],
              );
            }),
          ),
          Opacity(
            opacity: revelar,
            child: Transform.translate(
              offset: Offset(0, 20 * (1 - revelar)),
              child: Column(children: [
                Text(
                    _elegida == null
                        ? 'Era este'
                        : (acierto ? '¡Exacto!' : 'Casi, era este'),
                    style: TipografiaWrapped.titular(size: 30)),
                const SizedBox(height: 4),
                Text('«${correcta.title}»',
                    textAlign: TextAlign.center,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TipografiaWrapped.serif(size: 17)),
                Text(p.detalle,
                    style: TipografiaWrapped.texto(
                        size: 13, color: Colors.white70)),
              ]),
            ),
          ),
        ]);
  }
}

class _OpcionAdivina extends StatelessWidget {
  const _OpcionAdivina({
    required this.obra,
    required this.ancho,
    required this.letra,
    required this.revelar,
    required this.correcta,
    required this.elegida,
    required this.t,
  });
  final LibraryItem obra;
  final double ancho, revelar, t;
  final String letra;
  final bool correcta, elegida;

  @override
  Widget build(BuildContext context) {
    final escala = correcta ? 1 + .08 * revelar : 1 - .06 * revelar;
    return Opacity(
      opacity: correcta ? 1 : 1 - .6 * revelar,
      child: Transform.scale(
        scale: escala,
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Stack(clipBehavior: Clip.none, children: [
            Container(
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(8),
                boxShadow: correcta && revelar > 0
                    ? [
                        BoxShadow(
                            color: Colors.white.withValues(alpha: .5 * revelar),
                            blurRadius: 30,
                            spreadRadius: 2),
                      ]
                    : null,
                border: Border.all(
                    color: elegida
                        ? Colors.white
                        : Colors.white.withValues(alpha: 0),
                    width: 3),
              ),
              child: Transform.translate(
                offset: Offset(0, 3 * _deriva(t, letra.codeUnitAt(0) * 1.0)),
                child: _portada(obra, ancho, radio: 6),
              ),
            ),
            Positioned(
              left: -6,
              top: -6,
              child: Container(
                width: 26,
                height: 26,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: correcta && revelar > .5
                      ? const Color(0xFF06D6A0)
                      : Colors.white,
                  boxShadow: const [
                    BoxShadow(color: Colors.black54, blurRadius: 6),
                  ],
                ),
                child: correcta && revelar > .5
                    ? const Icon(Icons.check_rounded,
                        size: 18, color: Colors.black)
                    : Text(letra,
                        style: TipografiaWrapped.texto(
                            size: 12,
                            weight: FontWeight.w800,
                            color: Colors.black)),
              ),
            ),
          ]),
        ]),
      ),
    );
  }
}

// ============================================================ comparativa

/// Fila de la comparativa: qué se mide, antes, ahora y cómo se escribe.
typedef _Fila = ({
  String etiqueta,
  num antes,
  num ahora,
  String Function(num) formato
});

String _entero(num v) => miles(v.round());

List<_Fila> _filasComparativa(ResumenObras r) {
  final a = r.anterior;
  if (a == null) return const [];
  final filas = <_Fila>[
    (
      etiqueta: capitalizar(r.k.varios),
      antes: a.terminados.length,
      ahora: r.terminados.length,
      formato: _entero
    ),
  ];
  switch ((r, a)) {
    case (ResumenLibros l, ResumenLibros la):
      if (l.paginas > 0 || la.paginas > 0) {
        filas.add((
          etiqueta: 'Páginas',
          antes: la.paginas,
          ahora: l.paginas,
          formato: _entero
        ));
      }
      if (l.hayKindle || la.hayKindle) {
        filas.add((
          etiqueta: 'Horas en el Kindle',
          antes: la.segundos / 3600,
          ahora: l.segundos / 3600,
          formato: _entero
        ));
      }
    case (ResumenPantalla p, ResumenPantalla pa):
      filas.addAll([
        (
          etiqueta: 'Películas',
          antes: pa.peliculas.length,
          ahora: p.peliculas.length,
          formato: _entero
        ),
        (
          etiqueta: 'Series',
          antes: pa.series.length,
          ahora: p.series.length,
          formato: _entero
        ),
        (
          etiqueta: 'Horas de pantalla',
          antes: pa.minutosTotales / 60,
          ahora: p.minutosTotales / 60,
          formato: _entero
        ),
      ]);
    case (ResumenJuegos j, ResumenJuegos ja):
      filas.add((
        etiqueta: 'Logros',
        antes: ja.logrosDelAno.length,
        ahora: j.logrosDelAno.length,
        formato: _entero
      ));
    case (ResumenGeneral g, ResumenGeneral ga):
      for (final (tipo, nombre) in [
        (LibraryItemType.book, 'Libros'),
        (LibraryItemType.movieSeries, 'Series y pelis'),
        (LibraryItemType.game, 'Juegos'),
      ]) {
        filas.add((
          etiqueta: nombre,
          antes: ga.cuantos(tipo),
          ahora: g.cuantos(tipo),
          formato: _entero
        ));
      }
  }
  if (r.notaMedia != null && a.notaMedia != null) {
    filas.add((
      etiqueta: 'Nota media',
      antes: a.notaMedia!,
      ahora: r.notaMedia!,
      formato: (v) => '${decimal(v.toDouble())} ★'
    ));
  }
  return filas.take(5).toList();
}

/// Hay comparativa cuando el año anterior tiene datos de verdad.
bool _hayComparativa(ResumenObras r) =>
    (r.anterior?.terminados.length ?? 0) >= 3;

class _Comparativa extends StatelessWidget {
  const _Comparativa({required this.r, required this.t});
  final ResumenObras r;
  final double t;

  @override
  Widget build(BuildContext context) {
    final a = r.anterior!;
    final filas = _filasComparativa(r);
    final dif = r.terminados.length - a.terminados.length;
    final titulo = dif == 0
        ? 'Igual que en ${a.year}'
        : '${dif.abs()} ${dif.abs() == 1 ? r.k.uno : r.k.varios} ${dif > 0 ? 'más' : 'menos'} que en ${a.year}';
    final generoAntes = a.generos.isEmpty ? null : a.generos.first.key;
    final generoAhora = r.generos.isEmpty ? null : r.generos.first.key;
    return _Marco(r: r, children: [
      _etiqueta(t, 0, 'Frente a ${a.year}'),
      const SizedBox(height: 6),
      _titular(t, .04, titulo, size: 32),
      const SizedBox(height: 18),
      Aparece(
        t: t,
        desde: .12,
        child: Row(children: [
          const Expanded(child: SizedBox()),
          SizedBox(
            width: 64,
            child: Text('${a.year}',
                textAlign: TextAlign.right,
                style: TipografiaWrapped.etiqueta(color: Colors.white54)),
          ),
          SizedBox(
            width: 92,
            child: Text('${r.year}',
                textAlign: TextAlign.right,
                style: TipografiaWrapped.etiqueta(color: Colors.white)),
          ),
        ]),
      ),
      const SizedBox(height: 6),
      for (var i = 0; i < filas.length; i++)
        Aparece(
          t: t,
          desde: .16 + i * .07,
          dx: -30,
          dy: 0,
          child: _FilaComparativa(fila: filas[i], t: t, desde: .2 + i * .07),
        ),
      const Spacer(),
      if (generoAntes != null &&
          generoAhora != null &&
          normalizarTituloWrapped(generoAntes) !=
              normalizarTituloWrapped(generoAhora))
        Aparece(
          t: t,
          desde: .6,
          child: Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: Colors.white.withValues(alpha: .1),
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: Colors.white24),
            ),
            child: Row(children: [
              const Icon(Icons.swap_horiz_rounded, color: Colors.white),
              const SizedBox(width: 12),
              Expanded(
                child: Text.rich(
                  TextSpan(children: [
                    const TextSpan(text: 'Cambiaste '),
                    TextSpan(
                        text: generoAntes,
                        style: TipografiaWrapped.texto(
                            size: 13, weight: FontWeight.w800)),
                    const TextSpan(text: ' por '),
                    TextSpan(
                        text: generoAhora,
                        style: TipografiaWrapped.texto(
                            size: 13, weight: FontWeight.w800)),
                    const TextSpan(text: ' como género favorito.'),
                  ]),
                  style:
                      TipografiaWrapped.texto(size: 13, color: Colors.white70),
                ),
              ),
            ]),
          ),
        ),
    ]);
  }
}

class _FilaComparativa extends StatelessWidget {
  const _FilaComparativa(
      {required this.fila, required this.t, required this.desde});
  final _Fila fila;
  final double t, desde;

  @override
  Widget build(BuildContext context) {
    final sube = fila.ahora > fila.antes;
    final igual = (fila.ahora - fila.antes).abs() < 1e-9;
    final pct = fila.antes == 0
        ? null
        : ((fila.ahora - fila.antes) / fila.antes * 100).round();
    final color = igual
        ? Colors.white54
        : (sube ? const Color(0xFF06D6A0) : const Color(0xFFFF6B6B));
    return Container(
      margin: const EdgeInsets.symmetric(vertical: 5),
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
      decoration: BoxDecoration(
        color: Colors.white.withValues(alpha: .08),
        borderRadius: BorderRadius.circular(16),
      ),
      child: Row(children: [
        Expanded(
          child:
              Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(fila.etiqueta,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style:
                    TipografiaWrapped.texto(size: 13, weight: FontWeight.w800)),
            if (!igual && pct != null)
              Text('${sube ? '+' : ''}$pct %',
                  style: TipografiaWrapped.texto(
                      size: 11, weight: FontWeight.w800, color: color)),
          ]),
        ),
        SizedBox(
          width: 50,
          child: Text(fila.formato(fila.antes),
              textAlign: TextAlign.right,
              style: TipografiaWrapped.texto(size: 15, color: Colors.white54)),
        ),
        SizedBox(
          width: 28,
          child: Icon(
              igual
                  ? Icons.remove_rounded
                  : (sube
                      ? Icons.north_east_rounded
                      : Icons.south_east_rounded),
              size: 16,
              color: color),
        ),
        SizedBox(
          width: 64,
          child: FittedBox(
            fit: BoxFit.scaleDown,
            alignment: Alignment.centerRight,
            child: Contador(
              t: t,
              desde: desde,
              valor: fila.ahora,
              formato: fila.formato,
              estilo: TipografiaWrapped.titular(size: 22),
            ),
          ),
        ),
      ]),
    );
  }
}
