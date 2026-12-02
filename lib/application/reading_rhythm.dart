import '../domain/models.dart';

bool readingStatisticsHasPageMap(BookReadingStatistics statistics) =>
    statistics.pageUnit == 'page' || statistics.pageUnit == 'estimated_page';

Map<String, ({LibraryItem book, BookReadingStatistics statistics})>
    latestReadingSources(Iterable<LibraryItem> books) {
  final latest =
      <String, ({LibraryItem book, BookReadingStatistics statistics})>{};
  for (final book in books) {
    final sources = book.reading?.statistics;
    if (sources == null) continue;
    for (final entry in sources.entries) {
      if (entry.value.observedAt >=
          (latest[entry.key]?.statistics.observedAt ?? -1)) {
        latest[entry.key] = (book: book, statistics: entry.value);
      }
    }
  }
  return latest;
}

class ReadingRhythmWeek {
  ReadingRhythmWeek(this.start, this.days, Map<LibraryItem, int> pages)
      : books = List.unmodifiable(pages.entries.toList()
          ..sort((a, b) {
            final byPages = b.value.compareTo(a.value);
            return byPages == 0 ? a.key.id.compareTo(b.key.id) : byPages;
          })),
        total = pages.values.fold(0, (sum, count) => sum + count);

  final DateTime start;
  final int days;
  final List<MapEntry<LibraryItem, int>> books;
  final int total;

  DateTime get end => start.add(Duration(days: days - 1));
  double get rate => total / days;
}

class ReadingRhythm {
  ReadingRhythm(Iterable<LibraryItem> books, this.year,
      {required DateTime now}) {
    final today = DateTime.utc(now.year, now.month, now.day);
    final daysElapsed = (today.difference(start).inDays + 1).clamp(0, days);
    final weeklyPages =
        List.generate((daysElapsed + 6) ~/ 7, (_) => <LibraryItem, int>{});
    final readBooks = <String>{};
    var first = 12;
    var last = 1;
    for (final source in latestReadingSources(books).values) {
      final statistics = source.statistics;
      if (!readingStatisticsHasPageMap(statistics)) continue;
      for (final period in statistics.periods) {
        if (period.seconds == 0 || period.pages == 0) continue;
        final date = period.localDate;
        final day = DateTime.utc(date.year, date.month, date.day);
        final index = day.difference(start).inDays;
        if (index < 0 || index >= daysElapsed) continue;
        weeklyPages[index ~/ 7].update(
            source.book, (pages) => pages + period.pages,
            ifAbsent: () => period.pages);
        readBooks.add(source.book.id);
        if (date.month < first) first = date.month;
        if (date.month > last) last = date.month;
      }
    }
    weeks = List.unmodifiable([
      for (var i = 0; i < weeklyPages.length; i++)
        ReadingRhythmWeek(start.add(Duration(days: i * 7)),
            (daysElapsed - i * 7).clamp(1, 7), weeklyPages[i])
    ]);
    totalPages = weeks.fold(0, (sum, week) => sum + week.total);
    bookCount = readBooks.length;
    firstMonth = readBooks.isEmpty ? 1 : first;
    lastMonth = readBooks.isEmpty ? 12 : last;
  }

  final int year;
  late final List<ReadingRhythmWeek> weeks;
  late final int totalPages;
  late final int bookCount;
  late final int firstMonth;
  late final int lastMonth;

  DateTime get start => DateTime.utc(year);
  int get days => DateTime.utc(year + 1).difference(start).inDays;
}
