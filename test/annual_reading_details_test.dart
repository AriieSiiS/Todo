import 'package:flutter_test/flutter_test.dart';
import 'package:todo/application/annual_reading_details.dart';
import 'package:todo/domain/models.dart';

void main() {
  ReadingPeriod period(DateTime date, int seconds, int pages) => ReadingPeriod(
        start: date.millisecondsSinceEpoch ~/ 3600000 * 3600,
        seconds: seconds,
        pages: pages,
      );

  BookReadingStatistics source(
          String unit, int revision, List<ReadingPeriod> periods) =>
      BookReadingStatistics(
          pageUnit: unit, observedAt: revision, periods: periods);

  LibraryItem book(String id, Map<String, BookReadingStatistics> stats) =>
      LibraryItem(
        id: id,
        title: id,
        type: LibraryItemType.book,
        createdAt: DateTime(2027),
        updatedAt: DateTime(2027),
        reading: LibraryReading(
            progress: .1,
            observedAt: 1,
            page: '1',
            position: '',
            documents: [],
            cursors: {},
            quotes: [],
            statistics: stats),
      );

  test(
      'el acumulado alinea el día y mes y la actividad separa tiempo y páginas',
      () {
    final february = DateTime(2028, 2, 29, 10);
    final today = DateTime(2028, 3, 1, 19);
    final tomorrow = DateTime(2028, 3, 2, 19);
    final result = AnnualReadingDetails([
      book('Ficha antigua', {
        'lector:1': source('page', 1, [period(today, 1000, 99)])
      }),
      book('Libro actual', {
        'lector:1': source('page', 2, [
          period(february, 600, 15),
          period(today, 1200, 5),
          period(tomorrow, 600, 120),
          period(DateTime(2027, 2, 28, 12), 600, 7),
          period(DateTime(2027, 3, 1, 12), 600, 13),
          period(DateTime(2027, 3, 2, 12), 600, 90),
        ]),
        'lector:2': source('screen', 1, [period(today, 500, 8)]),
      }),
      book('Otra lectura', {
        'lector:3': source('estimated_page', 1, [period(today, 1800, 3)]),
      }),
    ], 2028, now: today);
    expect(result.pages.sublist(58), [0, 15, 23]);
    expect(result.previousPages.sublist(58), [7, 7, 20]);
    expect(result.habitSeconds[february.weekday - 1][10], 600);
    expect(result.habitSeconds[today.weekday - 1][19], 3500);
    expect(result.habitSeconds[tomorrow.weekday - 1][19], 0);
    expect(result.bookPace.map((entry) => entry.book.title),
        ['Libro actual', 'Otra lectura']);
    final pace = result.bookPace.first;
    expect(pace.pages, 20);
    expect(pace.totalSeconds, 2300);
    expect(pace.pagesPerHour, 40);
  });

  test(
      'un año cerrado llega a diciembre y un año sin páginas conserva sus hábitos',
      () {
    final end = DateTime(2027, 12, 31, 12);
    final now = DateTime(2028, 1, 1, 12);
    final books = [
      book('Libro', {
        'lector:1': source('screen', 1, [period(end, 500, 14)]),
      })
    ];
    final past = AnnualReadingDetails(books, 2027, now: now);
    expect(past.pages, hasLength(366));
    expect(past.pages.last, 0);
    expect(past.previousPages.last, 0);
    expect(past.bookPace, isEmpty);
    expect(past.habitSeconds[end.weekday - 1][12], 500);
    final current = AnnualReadingDetails(books, 2028, now: now);
    expect(current.pages, [0]);
    expect(current.habitSeconds.expand((row) => row), everyElement(0));
  });
}
