import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../application/reading_rhythm.dart';

const _meses = [
  'ene',
  'feb',
  'mar',
  'abr',
  'may',
  'jun',
  'jul',
  'ago',
  'sept',
  'oct',
  'nov',
  'dic',
];

String _fecha(DateTime date) => '${date.day} ${_meses[date.month - 1]}';

String _cantidad(int value) => value
    .toString()
    .replaceAllMapped(RegExp(r'\B(?=(\d{3})+(?!\d))'), (_) => '\u202f');

String _paginas(int value) =>
    '${_cantidad(value)} ${value == 1 ? 'página' : 'páginas'}';

class ReadingRhythmChart extends StatelessWidget {
  const ReadingRhythmChart({required this.rhythm, super.key});

  final ReadingRhythm rhythm;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final empty = rhythm.totalPages == 0;
    final count = rhythm.bookCount;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: colors.surface,
        border: Border.all(color: colors.outlineVariant),
        borderRadius: BorderRadius.circular(16),
      ),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 16, 20, 8),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          SizedBox(
            width: double.infinity,
            child: Wrap(
              spacing: 16,
              runSpacing: 6,
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text('Ritmo de lectura',
                    style: theme.textTheme.titleMedium
                        ?.copyWith(fontWeight: FontWeight.w800)),
                if (!empty)
                  Text(
                      '${_paginas(rhythm.totalPages)} · $count '
                      '${count == 1 ? 'libro' : 'libros'}',
                      style: theme.textTheme.bodySmall
                          ?.copyWith(color: colors.onSurfaceVariant)),
              ],
            ),
          ),
          Expanded(
            child: empty
                ? Center(
                    child: Text('Aún no hay páginas registradas este año.',
                        textAlign: TextAlign.center,
                        style: TextStyle(color: colors.onSurfaceVariant)))
                : Padding(
                    padding: const EdgeInsets.only(top: 12),
                    child: _RhythmPlot(rhythm: rhythm)),
          ),
        ]),
      ),
    );
  }
}

class _RhythmPlot extends StatelessWidget {
  const _RhythmPlot({required this.rhythm});
  final ReadingRhythm rhythm;

  String _detail(ReadingRhythmWeek week) {
    final start = _fecha(week.start);
    final dates = week.days == 1 ? start : '$start – ${_fecha(week.end)}';
    final rate = week.rate
        .toStringAsFixed(1)
        .replaceFirst(RegExp(r'\.0$'), '')
        .replaceAll('.', ',');
    return [
      '$dates · $rate ${rate == '1' ? 'página' : 'páginas'}/día',
      if (week.books.isEmpty) 'Sin páginas registradas',
      for (final book in week.books)
        '${book.key.title} · ${_paginas(book.value)}',
    ].join('\n');
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return LayoutBuilder(builder: (context, constraints) {
      final size = constraints.biggest;
      if (size.width < 100 || size.height < 100) return const SizedBox.shrink();
      final plot = Rect.fromLTRB(38, 48, size.width - 16, size.height - 44);
      final scale = _RhythmScale(rhythm, plot);
      return Stack(fit: StackFit.expand, children: [
        CustomPaint(
            painter: _RhythmPainter(scale, theme.colorScheme,
                theme.textTheme.bodySmall ?? const TextStyle())),
        for (final week in scale.weeks)
          Positioned(
            left: scale.left(week),
            top: plot.top - 14,
            width: scale.right(week) - scale.left(week),
            height: plot.height + 32,
            child: Tooltip(
              message: _detail(week),
              triggerMode: TooltipTriggerMode.tap,
              waitDuration: const Duration(milliseconds: 250),
              child: const ColoredBox(color: Colors.transparent),
            ),
          ),
      ]);
    });
  }
}

class _RhythmScale {
  _RhythmScale(this.rhythm, this.plot) {
    start = DateTime.utc(rhythm.year, rhythm.firstMonth);
    final end = DateTime.utc(rhythm.year, rhythm.lastMonth + 1);
    days = end.difference(start).inDays;
    weeks = rhythm.weeks
        .where((week) => !week.end.isBefore(start) && week.start.isBefore(end))
        .toList();
  }

  final ReadingRhythm rhythm;
  final Rect plot;
  late final DateTime start;
  late final int days;
  late final List<ReadingRhythmWeek> weeks;

  double x(DateTime date, [double offset = 0]) =>
      plot.left + plot.width * (date.difference(start).inDays + offset) / days;

  double left(ReadingRhythmWeek week) => math.max(plot.left, x(week.start));
  double right(ReadingRhythmWeek week) =>
      math.min(plot.right, x(week.start, week.days.toDouble()));
}

class _RhythmPainter extends CustomPainter {
  _RhythmPainter(this.scale, this.colors, this.textStyle);

  final _RhythmScale scale;
  final ColorScheme colors;
  final TextStyle textStyle;

  static const _light = [
    Color(0xff218477),
    Color(0xffb96526),
    Color(0xff7658aa),
    Color(0xff326e9c),
    Color(0xff967019),
    Color(0xffa64f73),
  ];
  static const _dark = [
    Color(0xff70c9b3),
    Color(0xffefac76),
    Color(0xffbc9de9),
    Color(0xff86bce8),
    Color(0xffe3c268),
    Color(0xffe99ab9),
  ];

  TextPainter _text(String value, {bool bold = false, double? maxWidth}) {
    return TextPainter(
      text: TextSpan(
          text: value,
          style: textStyle.copyWith(
            color: bold ? colors.onSurface : colors.onSurfaceVariant,
            fontSize: 11,
            fontWeight: bold ? FontWeight.w600 : FontWeight.normal,
          )),
      textDirection: TextDirection.ltr,
      maxLines: 1,
      ellipsis: '…',
    )..layout(maxWidth: maxWidth ?? double.infinity);
  }

  @override
  void paint(Canvas canvas, Size size) {
    final plot = scale.plot;
    final rhythm = scale.rhythm;
    final weeks = scale.weeks;
    final peak = weeks.map((week) => week.rate).reduce(math.max);
    final target = peak / 4;
    var step = 1;
    while (step * 5 < target) {
      step *= 10;
    }
    step *= target <= step ? 1 : (target <= step * 2 ? 2 : 5);
    final ticks = math.max(2, (peak / step).ceil());
    final grid = Paint()..color = colors.outlineVariant.withValues(alpha: .55);
    for (var i = 0; i <= ticks; i++) {
      final y = plot.bottom - plot.height * i / ticks;
      canvas.drawLine(Offset(plot.left, y), Offset(plot.right, y), grid);
      final label = _text('${i * step}');
      label.paint(
          canvas, Offset(plot.left - label.width - 8, y - label.height / 2));
      label.dispose();
    }
    _text('Páginas/día')
      ..paint(canvas, Offset(plot.left, 0))
      ..dispose();
    final monthStep =
        plot.width < (rhythm.lastMonth - rhythm.firstMonth + 1) * 37 ? 2 : 1;
    for (var month = rhythm.firstMonth;
        month <= rhythm.lastMonth;
        month += monthStep) {
      final x = scale.x(DateTime.utc(rhythm.year, month));
      _text(_meses[month - 1])
        ..paint(canvas, Offset(x, plot.bottom + 22))
        ..dispose();
    }

    final palette = colors.brightness == Brightness.dark ? _dark : _light;
    final bookColors = <String, Color>{};
    final points = <Offset>[
      for (final week in weeks)
        Offset(scale.x(week.start, week.days / 2),
            plot.bottom - plot.height * week.rate / (ticks * step)),
    ];
    final first = points.first;
    final last = points.last;
    final startX = scale.x(weeks.first.start);
    final end = scale.x(weeks.last.start, weeks.last.days.toDouble());
    final line = Path()
      ..moveTo(startX, first.dy)
      ..lineTo(first.dx, first.dy);
    for (var i = 1; i < points.length; i++) {
      final a = points[i - 1], b = points[i];
      final mid = (a.dx + b.dx) / 2;
      line.cubicTo(mid, a.dy, mid, b.dy, b.dx, b.dy);
    }
    line.lineTo(end, last.dy);
    final area = Path.from(line)
      ..lineTo(end, plot.bottom)
      ..lineTo(startX, plot.bottom)
      ..close();

    final labels = <({String title, int start, int end, Color color})>[];
    var start = 0;
    while (start < weeks.length) {
      final book = weeks[start].books.firstOrNull?.key;
      var stop = start + 1;
      while (stop < weeks.length &&
          weeks[stop].books.firstOrNull?.key.id == book?.id) {
        stop++;
      }
      final color = book == null
          ? colors.outlineVariant
          : bookColors.putIfAbsent(
              book.id, () => palette[bookColors.length % palette.length]);
      final left = scale.left(weeks[start]);
      final right = scale.right(weeks[stop - 1]);
      canvas.save();
      canvas
          .clipRect(Rect.fromLTRB(left, plot.top - 2, right, plot.bottom + 2));
      canvas.drawPath(
          area,
          Paint()
            ..shader = LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [
                color.withValues(alpha: .35),
                color.withValues(alpha: .025)
              ],
            ).createShader(plot));
      canvas.drawPath(
          line,
          Paint()
            ..color = color
            ..strokeWidth = 2.2
            ..style = PaintingStyle.stroke);
      canvas.restore();
      if (book != null) {
        canvas.drawRRect(
            RRect.fromRectAndRadius(
                Rect.fromLTRB(left, plot.bottom + 10, right, plot.bottom + 14),
                const Radius.circular(2)),
            Paint()..color = color);
        labels.add((title: book.title, start: start, end: stop, color: color));
      }
      start = stop;
    }
    labels.sort((a, b) => (b.end - b.start).compareTo(a.end - a.start));
    final occupied = <Rect>[];
    for (final span in labels) {
      var anchor = points[(span.start + span.end - 1) ~/ 2];
      for (var index = span.start; index < span.end; index++) {
        if (points[index].dy < anchor.dy) anchor = points[index];
      }
      final label =
          _text(span.title, bold: true, maxWidth: math.min(148, plot.width));
      anchor = Offset(anchor.dx.clamp(plot.left, plot.right), anchor.dy);
      final x = (anchor.dx - label.width / 2)
          .clamp(plot.left, plot.right - label.width);
      var ceiling = anchor.dy;
      for (final point in points) {
        if (point.dx >= x - 5 && point.dx <= x + label.width + 5) {
          ceiling = math.min(ceiling, point.dy);
        }
      }
      for (final offset in [12.0, 28.0]) {
        final y = ceiling - label.height - offset;
        final box = Rect.fromLTWH(x, y, label.width, label.height);
        if (y < 16 || occupied.any((previous) => previous.overlaps(box))) {
          continue;
        }
        label.paint(canvas, Offset(x, y));
        canvas.drawLine(
            Offset(anchor.dx, y + label.height + 2),
            Offset(anchor.dx, anchor.dy - 4),
            Paint()..color = span.color.withValues(alpha: .55));
        occupied.add(box.inflate(4));
        break;
      }
      label.dispose();
    }
  }

  @override
  bool shouldRepaint(covariant _RhythmPainter oldDelegate) =>
      oldDelegate.scale.rhythm != scale.rhythm ||
      oldDelegate.scale.plot != scale.plot ||
      oldDelegate.colors != colors ||
      oldDelegate.textStyle != textStyle;
}
