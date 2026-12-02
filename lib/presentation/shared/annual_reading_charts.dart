part of 'book_statistics_panel.dart';

class _AnnualChartCard extends StatelessWidget {
  const _AnnualChartCard(
      {required this.title, this.caption, required this.child});

  final String title;
  final String? caption;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
          color: colors.surface,
          border: Border.all(color: colors.outlineVariant),
          borderRadius: BorderRadius.circular(16)),
      child: Padding(
        padding: const EdgeInsets.all(18),
        child:
            Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Text(title,
              style: theme.textTheme.titleMedium
                  ?.copyWith(fontWeight: FontWeight.w800)),
          if (caption case final description?)
            Text(description,
                style: theme.textTheme.bodySmall
                    ?.copyWith(color: colors.onSurfaceVariant)),
          const SizedBox(height: 14),
          Expanded(child: child),
        ]),
      ),
    );
  }
}

class _CumulativePagesChart extends StatefulWidget {
  const _CumulativePagesChart({required this.details, super.key});
  final AnnualReadingDetails details;

  @override
  State<_CumulativePagesChart> createState() => _CumulativePagesChartState();
}

class _CumulativePagesChartState extends State<_CumulativePagesChart> {
  int? _day;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final details = widget.details;
    final pages = details.pages;
    final previous = details.previousPages;
    final comparable = (previous.lastOrNull ?? 0) > 0;
    final hasData = (pages.lastOrNull ?? 0) > 0 || comparable;
    final number = MaterialLocalizations.of(context).formatDecimal;

    return _AnnualChartCard(
      title: 'Páginas acumuladas',
      caption: 'Desde el 1 de enero',
      child: hasData
          ? Builder(builder: (context) {
              final selected =
                  (_day ?? pages.length - 1).clamp(0, pages.length - 1);
              final date = AnnualReadingDetails.axisDate(selected);
              final marked = _day != null;

              Widget total(Color color, int year, int count) =>
                  Row(mainAxisSize: MainAxisSize.min, children: [
                    Container(
                        width: 15,
                        height: 3,
                        decoration: BoxDecoration(
                            color: color,
                            borderRadius: BorderRadius.circular(2))),
                    const SizedBox(width: 6),
                    Text(
                        '$year · ${number(count)} ${count == 1 ? 'página' : 'páginas'}'),
                  ]);

              return Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Wrap(spacing: 16, runSpacing: 4, children: [
                      Text('${date.day} ${_annualMonths[date.month - 1]}',
                          style: theme.textTheme.bodyMedium
                              ?.copyWith(fontWeight: FontWeight.w700)),
                      total(colors.primary, details.year, pages[selected]),
                      if (comparable)
                        total(colors.tertiary, details.year - 1,
                            previous[selected]),
                    ]),
                    const SizedBox(height: 8),
                    Expanded(child: LayoutBuilder(builder: (context, box) {
                      final bounds = Rect.fromLTRB(
                          54, 14, box.maxWidth - 16, box.maxHeight - 30);
                      if (bounds.width < 24 || bounds.height < 24) {
                        return const SizedBox.shrink();
                      }
                      void select(Offset position) {
                        final fraction =
                            ((position.dx - bounds.left) / bounds.width)
                                .clamp(0, 1);
                        final index = (fraction * (pages.length - 1)).round();
                        if (_day != index) setState(() => _day = index);
                      }

                      return MouseRegion(
                        onHover: (event) => select(event.localPosition),
                        onExit: (_) {
                          if (_day != null) setState(() => _day = null);
                        },
                        child: GestureDetector(
                          behavior: HitTestBehavior.opaque,
                          onTapDown: (event) => select(event.localPosition),
                          child: CustomPaint(
                            painter: _CumulativePagesPainter(
                                bounds: bounds,
                                pages: pages,
                                previous: comparable ? previous : const [],
                                selected: marked ? selected : null,
                                colors: colors,
                                textStyle: theme.textTheme.bodySmall ??
                                    const TextStyle(),
                                number: number),
                            child: const SizedBox.expand(),
                          ),
                        ),
                      );
                    })),
                  ]);
            })
          : const Center(
              child: Text('Aún no hay páginas registradas en este intervalo.')),
    );
  }
}

const _annualMonths = [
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

class _CumulativePagesPainter extends CustomPainter {
  const _CumulativePagesPainter(
      {required this.bounds,
      required this.pages,
      required this.previous,
      required this.selected,
      required this.colors,
      required this.textStyle,
      required this.number});

  final Rect bounds;
  final List<int> pages, previous;
  final int? selected;
  final ColorScheme colors;
  final TextStyle textStyle;
  final String Function(int) number;

  TextPainter _label(String text) => TextPainter(
        text: TextSpan(
            text: text,
            style: textStyle.copyWith(
                color: colors.onSurfaceVariant, fontSize: 11)),
        textDirection: TextDirection.ltr,
      )..layout();

  @override
  void paint(Canvas canvas, Size size) {
    final peak = math.max(pages.last, previous.lastOrNull ?? 0);
    final interval = peak / 5;
    var step = 1;
    while (step * 5 < interval) {
      step *= 10;
    }
    step *= interval <= step ? 1 : (interval <= step * 2 ? 2 : 5);
    final ticks = math.max(2, (peak / step).ceil());
    final top = step * ticks;
    double x(int index) =>
        bounds.left + bounds.width * index / math.max(1, pages.length - 1);
    double y(int value) => bounds.bottom - bounds.height * value / top;
    final grid = Paint()..color = colors.outlineVariant.withValues(alpha: .65);

    for (var tick = 0; tick <= ticks; tick++) {
      final level = tick * step;
      final at = y(level);
      canvas.drawLine(Offset(bounds.left, at), Offset(bounds.right, at), grid);
      final label = _label(number(level));
      label.paint(
          canvas, Offset(bounds.left - label.width - 8, at - label.height / 2));
      label.dispose();
    }

    final monthStep = bounds.width < 480 ? 2 : 1;
    for (var month = 1; month <= 12; month += monthStep) {
      final index = AnnualReadingDetails.dayIndex(DateTime.utc(2000, month));
      if (index >= pages.length) break;
      final label = _label(_annualMonths[month - 1]);
      label.paint(
          canvas,
          Offset(math.min(x(index), bounds.right - label.width),
              bounds.bottom + 8));
      label.dispose();
    }

    void series(List<int> values, Color color, {required bool fill}) {
      final line = Path()..moveTo(bounds.left, y(values.first));
      for (var index = 1; index < values.length; index++) {
        line
          ..lineTo(x(index), y(values[index - 1]))
          ..lineTo(x(index), y(values[index]));
      }
      if (fill && values.length > 1) {
        canvas.drawPath(
            Path.from(line)
              ..lineTo(bounds.right, bounds.bottom)
              ..lineTo(bounds.left, bounds.bottom)
              ..close(),
            Paint()
              ..shader = LinearGradient(
                begin: Alignment.topCenter,
                end: Alignment.bottomCenter,
                colors: [
                  color.withValues(alpha: .24),
                  color.withValues(alpha: .035)
                ],
              ).createShader(bounds));
      }
      canvas.drawPath(
          line,
          Paint()
            ..color = color
            ..strokeWidth = fill ? 2.5 : 1.8
            ..style = PaintingStyle.stroke);
      if (values.length == 1) {
        canvas.drawCircle(
            Offset(bounds.left, y(values.first)), 3.5, Paint()..color = color);
      }
    }

    if (previous.isNotEmpty) series(previous, colors.tertiary, fill: false);
    series(pages, colors.primary, fill: true);
    if (selected case final day?) {
      final at = x(day);
      canvas.drawLine(Offset(at, bounds.top), Offset(at, bounds.bottom),
          Paint()..color = colors.onSurfaceVariant.withValues(alpha: .45));
      if (previous.isNotEmpty) {
        canvas.drawCircle(Offset(at, y(previous[day])), 3.5,
            Paint()..color = colors.tertiary);
      }
      canvas.drawCircle(
          Offset(at, y(pages[day])), 4, Paint()..color = colors.primary);
    }
  }

  @override
  bool shouldRepaint(covariant _CumulativePagesPainter oldDelegate) =>
      oldDelegate.bounds != bounds ||
      oldDelegate.pages != pages ||
      oldDelegate.previous != previous ||
      oldDelegate.selected != selected ||
      oldDelegate.colors != colors ||
      oldDelegate.textStyle != textStyle;
}

class _AnnualHabitMap extends StatelessWidget {
  const _AnnualHabitMap({required this.habits});
  final List<List<int>> habits;

  String _hour(int hour) => '${hour.toString().padLeft(2, '0')}:00';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final label =
        theme.textTheme.bodySmall?.copyWith(color: colors.onSurfaceVariant);
    final maximum = habits.expand((row) => row).fold(0, math.max);
    Color tone(double fraction) => Color.lerp(
        colors.onSurface.withValues(alpha: .08),
        colors.primary,
        math.sqrt(fraction))!;
    Widget sample(double value) => Container(
        width: 16,
        height: 13,
        decoration: BoxDecoration(
            color: tone(value), borderRadius: BorderRadius.circular(3)));

    return _AnnualChartCard(
      title: 'Tiempo por día y hora',
      caption: 'Hora local · El color indica el tiempo leído',
      child: maximum == 0
          ? const Center(
              child: Text('Aún no hay tiempo de lectura registrado.'))
          : LayoutBuilder(builder: (context, constraints) {
              final compact = constraints.maxWidth < 650;
              final height = ((constraints.maxHeight - 54) / 7)
                  .clamp(14.0, double.infinity);
              return SingleChildScrollView(
                  child: Column(children: [
                Table(
                    columnWidths: {0: FixedColumnWidth(compact ? 36 : 90)},
                    defaultVerticalAlignment: TableCellVerticalAlignment.middle,
                    children: [
                      TableRow(children: [
                        const SizedBox(height: 24),
                        for (var hour = 0; hour < 24; hour++)
                          if (hour % (compact ? 4 : 3) == 0)
                            SizedBox(
                                height: 24,
                                child: OverflowBox(
                                    minWidth: 0,
                                    maxWidth: 48,
                                    alignment: Alignment.centerLeft,
                                    child: Text(_hour(hour),
                                        maxLines: 1, style: label)))
                          else
                            const SizedBox.shrink(),
                      ]),
                      for (var day = 0; day < 7; day++)
                        TableRow(children: [
                          Text(
                              compact
                                  ? _readingWeekdays[day].substring(0, 3)
                                  : _readingWeekdays[day],
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: label),
                          for (var hour = 0; hour < 24; hour++)
                            Padding(
                                padding: const EdgeInsets.all(1.5),
                                child: Tooltip(
                                  message:
                                      '${_readingWeekdays[day]} · ${_hour(hour)}–${_hour(hour + 1)}'
                                      ' · ${readingDuration(habits[day][hour])}',
                                  triggerMode: TooltipTriggerMode.tap,
                                  child: Container(
                                      height: height - 3,
                                      decoration: BoxDecoration(
                                          color:
                                              tone(habits[day][hour] / maximum),
                                          borderRadius:
                                              BorderRadius.circular(3))),
                                )),
                        ]),
                    ]),
                const SizedBox(height: 9),
                Row(mainAxisAlignment: MainAxisAlignment.end, children: [
                  Text('0 min', style: label),
                  const SizedBox(width: 6),
                  for (final level in [0.0, .12, .35, .65, 1.0]) ...[
                    sample(level),
                    const SizedBox(width: 3),
                  ],
                  Text(readingDuration(maximum), style: label),
                ]),
              ]));
            }),
    );
  }
}

class _AnnualBookPaceChart extends StatelessWidget {
  const _AnnualBookPaceChart(
      {required this.pace, this.coverBuilder, this.onOpenBook});
  final List<AnnualBookPace> pace;
  final Widget Function(LibraryItem book)? coverBuilder;
  final ValueChanged<LibraryItem>? onOpenBook;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final number = MaterialLocalizations.of(context).formatDecimal;
    final cover = coverBuilder;
    return _AnnualChartCard(
      title: 'Páginas por hora',
      caption:
          'Ritmo calculado con el tiempo de lectura que tiene mapa de páginas',
      child: pace.isEmpty
          ? const Center(
              child: Text('Aún no hay páginas registradas para comparar.'))
          : ListView.separated(
              itemCount: pace.length,
              separatorBuilder: (context, index) =>
                  Divider(height: 22, color: colors.outlineVariant),
              itemBuilder: (context, index) {
                final entry = pace[index];
                final value = entry.pagesPerHour
                    .toStringAsFixed(1)
                    .replaceFirst(RegExp(r'\.0$'), '')
                    .replaceAll('.', ',');
                return _ReadingBookLink(
                    book: entry.book,
                    onOpenBook: onOpenBook,
                    child: Row(
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: [
                          if (cover != null) ...[
                            ClipRRect(
                                borderRadius: BorderRadius.circular(5),
                                child: SizedBox(
                                    width: 36,
                                    height: 52,
                                    child: cover(entry.book))),
                            const SizedBox(width: 12),
                          ],
                          Expanded(
                              child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                Row(children: [
                                  Expanded(
                                      child: Text(entry.book.title,
                                          maxLines: 1,
                                          overflow: TextOverflow.ellipsis,
                                          style: theme.textTheme.titleSmall
                                              ?.copyWith(
                                                  fontWeight:
                                                      FontWeight.w700))),
                                  const SizedBox(width: 12),
                                  Text('$value pág./h',
                                      style: theme.textTheme.titleSmall
                                          ?.copyWith(
                                              color: colors.primary,
                                              fontWeight: FontWeight.w800)),
                                ]),
                                const SizedBox(height: 4),
                                ClipRRect(
                                    borderRadius: BorderRadius.circular(3),
                                    child: LinearProgressIndicator(
                                      minHeight: 6,
                                      value: entry.pagesPerHour /
                                          pace.first.pagesPerHour,
                                      backgroundColor: colors.onSurface
                                          .withValues(alpha: .075),
                                    )),
                                const SizedBox(height: 5),
                                Text(
                                    '${number(entry.pages)} ${entry.pages == 1 ? 'página' : 'páginas'}'
                                    ' · ${readingDuration(entry.totalSeconds)} en total'
                                    '${entry.mappedSeconds == entry.totalSeconds ? '' : ' · ${readingDuration(entry.mappedSeconds)} con mapa de páginas'}',
                                    style: theme.textTheme.bodySmall?.copyWith(
                                        color: colors.onSurfaceVariant)),
                              ])),
                        ]));
              },
            ),
    );
  }
}
