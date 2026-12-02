import 'dart:ui' show PointerDeviceKind;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:todo/application/reading_rhythm.dart';
import 'package:todo/domain/models.dart';
import 'package:todo/presentation/shared/book_statistics_panel.dart';

void main() {
  int hour(DateTime date) => (date.millisecondsSinceEpoch ~/ 3600000) * 3600;
  BookReadingStatistics stats(int observed, List<ReadingPeriod> periods) =>
      BookReadingStatistics(observedAt: observed, periods: periods);

  LibraryItem book(String id, Map<String, BookReadingStatistics> sources) =>
      LibraryItem(
        id: id,
        title: id,
        type: LibraryItemType.book,
        createdAt: DateTime(2026),
        updatedAt: DateTime(2026),
        reading: LibraryReading(
            progress: .1,
            observedAt: 100,
            page: '1',
            position: '',
            documents: [],
            cursors: {},
            quotes: [],
            statistics: sources),
      );

  ReadingPeriod pages(DateTime date, int value) =>
      ReadingPeriod(start: hour(date), seconds: 120, pages: value);

  testWidgets(
      'el resumen anual abre por mes y permite acceder a todas las vistas',
      (tester) async {
    tester.view.physicalSize = const Size(1100, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    await tester.pumpWidget(const MaterialApp(
        home: Scaffold(body: AnnualReadingStatisticsDialog(books: []))));

    expect(find.text('Mes a mes'), findsNWidgets(2));
    expect(find.text('Ritmo de lectura'), findsNothing);
    await tester.tap(find.text('Calendario'));
    await tester.pumpAndSettle();
    expect(find.text('Menos'), findsOneWidget);
    final year = DateTime.now().year;
    final firstDay = find.byTooltip('1/1/$year');
    expect(firstDay, findsOneWidget);
    expect(find.byTooltip('31/12/$year'), findsOneWidget);
    expect(tester.getSize(firstDay).height, greaterThan(35));
    expect(find.text('Dic'), findsOneWidget);
    await tester.tap(find.text('Ritmo'));
    await tester.pumpAndSettle();
    expect(find.text('Ritmo de lectura'), findsOneWidget);
    expect(
        find.text('Aún no hay páginas registradas este año.'), findsOneWidget);
    await tester.tap(find.text('Acumulado'));
    await tester.pumpAndSettle();
    expect(find.text('Páginas acumuladas'), findsOneWidget);
    await tester.tap(find.text('Estantería'));
    await tester.pumpAndSettle();
    expect(find.text('Más tiempo dedicado'), findsOneWidget);
    await tester.tap(find.text('Ritmo por libro'));
    await tester.pumpAndSettle();
    expect(find.text('Páginas por hora'), findsOneWidget);
    await tester.tap(find.text('Récords y hábitos'));
    await tester.pumpAndSettle();
    expect(find.text('Tus hábitos'), findsOneWidget);
    await tester.tap(find.text('Mapa de hábitos'));
    await tester.pumpAndSettle();
    expect(find.text('Tiempo por día y hora'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  test(
      'el ritmo semanal atribuye páginas a su libro sin sumar pantallas ni duplicados',
      () {
    final first = DateTime(2026, 1, 1, 12);
    final second = DateTime(2026, 1, 3, 12);
    final recent = DateTime(2026, 1, 16, 12);
    final data = ReadingRhythm([
      book('Registro antiguo', {
        'lector:1': BookReadingStatistics(
            observedAt: 1, pageUnit: 'page', periods: [pages(first, 99)])
      }),
      book('Frankenstein', {
        'lector:1':
            BookReadingStatistics(observedAt: 2, pageUnit: 'page', periods: [
          pages(first, 27),
          pages(recent, 4),
          pages(DateTime(2025, 12, 31, 12), 70),
          pages(DateTime(2026, 1, 18, 12), 70)
        ])
      }),
      book('La Odisea', {
        'lector:2': BookReadingStatistics(
            observedAt: 2,
            pageUnit: 'estimated_page',
            periods: [pages(second, 8)])
      }),
      book('Sin mapa', {
        'lector:3': BookReadingStatistics(
            observedAt: 2, pageUnit: 'screen', periods: [pages(second, 99)])
      }),
    ], 2026, now: recent);
    expect(data.totalPages, 39);
    expect(data.bookCount, 2);
    expect(data.weeks.map((week) => week.rate), [5, 0, 2]);
    expect(
        data.weeks.first.books.map((entry) => (entry.key.title, entry.value)),
        [('Frankenstein', 27), ('La Odisea', 8)]);
    expect(data.weeks.last.end, DateTime.utc(2026, 1, 16));
    expect(data.firstMonth, 1);
    expect(data.lastMonth, 1);
  });

  test('el gráfico abarca los meses con páginas del año elegido', () {
    final data = ReadingRhythm([
      book('Libro', {
        'lector:1':
            BookReadingStatistics(observedAt: 1, pageUnit: 'page', periods: [
          pages(DateTime(2026, 3, 1, 12), 5),
          pages(DateTime(2026, 5, 31, 12), 6),
          pages(DateTime(2026, 6, 1, 12), 0),
        ]),
      }),
    ], 2026, now: DateTime(2026, 11, 25));
    expect(data.firstMonth, 3);
    expect(data.lastMonth, 5);
  });

  testWidgets(
      'se pueden consultar las páginas de cada libro al señalar un tramo',
      (tester) async {
    tester.view.physicalSize = const Size(680, 700);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    final year = DateTime.now().year - 1;
    final date = DateTime(year, 1, 2, 12);
    await tester.pumpWidget(MaterialApp(
        theme: ThemeData.dark(),
        home: Scaffold(
            body: AnnualReadingStatisticsDialog(books: [
          book('Frankenstein', {
            'lector:1': BookReadingStatistics(
                observedAt: 2,
                pageUnit: 'page',
                periods: [
                  pages(date, 29),
                  pages(DateTime(year - 1, 1, 2, 12), 8),
                ]),
            'lector:frankenstein-sin-mapa': BookReadingStatistics(
                observedAt: 1, pageUnit: 'screen', periods: [pages(date, 12)]),
          }),
          book('La Odisea', {
            'lector:2': BookReadingStatistics(
                observedAt: 2,
                pageUnit: 'estimated_page',
                periods: [pages(date, 6)])
          }),
        ]))));
    await tester.tap(find.byTooltip('Elegir año'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('$year').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Ritmo'));
    await tester.pumpAndSettle();
    expect(find.text('35 páginas · 2 libros'), findsOneWidget);

    const detail = '1 ene – 7 ene · 5 páginas/día\n'
        'Frankenstein · 29 páginas\nLa Odisea · 6 páginas';
    final week = find.byTooltip(detail);
    final mouse = await tester.createGesture(kind: PointerDeviceKind.mouse);
    await mouse.addPointer(location: tester.getCenter(week));
    await tester.pumpAndSettle(const Duration(milliseconds: 350));
    expect(find.text(detail, findRichText: true), findsOneWidget);
    await mouse.removePointer();
    await tester.pumpAndSettle();

    await tester.tap(find.text('Acumulado'));
    await tester.pumpAndSettle();
    expect(find.text('$year · 35 páginas'), findsOneWidget);
    expect(find.text('${year - 1} · 8 páginas'), findsOneWidget);

    await tester.tap(find.text('Estantería'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Ritmo por libro'));
    await tester.pumpAndSettle();
    expect(find.text('870 pág./h'), findsOneWidget);
    expect(find.text('29 páginas · 4 min en total · 2 min con mapa de páginas'),
        findsOneWidget);

    await tester.tap(find.text('Récords y hábitos'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Mapa de hábitos'));
    await tester.pumpAndSettle();
    expect(
        find.byWidgetPredicate((widget) =>
            widget is Tooltip &&
            (widget.message?.endsWith('12:00–13:00 · 6 min') ?? false)),
        findsOneWidget);
  });
  test(
      'el resumen anual separa años, reúne días y respeta rachas sin horas ficticias',
      () {
    final summary = ReadingStatisticsSummary([
      stats(100, [
        ReadingPeriod(
            start: hour(DateTime(2025, 12, 31, 12)), seconds: 600, pages: 4),
        ReadingPeriod(
            start: hour(DateTime(2026, 1, 1, 12)), seconds: 120, pages: 2),
        ReadingPeriod(
            start: hour(DateTime(2026, 1, 1, 15)), seconds: 180, pages: 3),
        ReadingPeriod(
            start: hour(DateTime(2026, 1, 2, 12)), seconds: 60, pages: 1),
        ReadingPeriod(
            start: hour(DateTime(2026, 1, 4, 12)), seconds: 90, pages: 1),
      ])
    ], year: 2026);
    expect(summary.seconds, 450);
    expect(summary.pages, 7);
    expect(summary.days, 3);
    expect(summary.longestStreak, 2);
    expect(summary.monthlySeconds.first, 450);
    expect(ReadingStatisticsSummary([]).seconds, 0);
  });
  test(
      'el resumen global no duplica el mismo historial al unir fichas o dispositivos',
      () {
    final now = DateTime(2026);
    LibraryItem book(String id, int observed, int seconds) => LibraryItem(
          id: id,
          title: id,
          type: LibraryItemType.book,
          createdAt: now,
          updatedAt: now,
          reading: LibraryReading(
              progress: .1,
              observedAt: observed,
              page: '1',
              position: '',
              documents: [],
              cursors: {},
              quotes: [],
              statistics: {
                'historial:1': stats(observed,
                    [ReadingPeriod(start: 3600, seconds: seconds, pages: 1)])
              }),
        );
    final sources = combinedReadingStatistics(
        [book('primero', 100, 60), book('segundo', 200, 120)]);
    expect(sources.length, 1);
    expect(ReadingStatisticsSummary(sources.values).seconds, 120);
    final restored =
        LibraryReading.fromJson(book('primero', 100, 60).reading!.toJson());
    expect(restored.statistics.values.single.periods.single.seconds, 60);
  });
}
