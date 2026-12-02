import '../domain/models.dart';
import 'reading_rhythm.dart';

// Un calendario bisiesto de referencia mantiene alineados el mes y el día.
final _axisStart = DateTime.utc(2000);

class AnnualBookPace {
  const AnnualBookPace(
      {required this.book,
      required this.pages,
      required this.mappedSeconds,
      required this.totalSeconds});

  final LibraryItem book;
  final int pages, mappedSeconds, totalSeconds;

  double get pagesPerHour => pages * 3600 / mappedSeconds;
}

class AnnualReadingDetails {
  AnnualReadingDetails(Iterable<LibraryItem> books, this.year,
      {required DateTime now}) {
    final days = year > now.year
        ? 0
        : year < now.year
            ? 366
            : dayIndex(now) + 1;
    final dailyPages = List.filled(days, 0);
    final priorDailyPages = List.filled(days, 0);
    final habits = List.generate(7, (_) => List.filled(24, 0));
    final booksByTime = <LibraryItem, ({int pages, int mapped, int total})>{};

    for (final source in latestReadingSources(books).values) {
      final statistics = source.statistics;
      final mapped = readingStatisticsHasPageMap(statistics);
      var pageCount = 0, mappedTime = 0, totalTime = 0;
      for (final period in statistics.periods) {
        final date = period.localDate;
        if (period.seconds <= 0 || date.year < year - 1 || date.year > year) {
          continue;
        }
        final index = dayIndex(date);
        if (index >= days) continue;
        if (date.year == year - 1) {
          if (mapped) priorDailyPages[index] += period.pages;
          continue;
        }
        habits[date.weekday - 1][date.hour] += period.seconds;
        totalTime += period.seconds;
        if (mapped) {
          dailyPages[index] += period.pages;
          mappedTime += period.seconds;
          pageCount += period.pages;
        }
      }
      final book = source.book;
      final existing = booksByTime[book] ?? (pages: 0, mapped: 0, total: 0);
      booksByTime[book] = (
        pages: existing.pages + pageCount,
        mapped: existing.mapped + mappedTime,
        total: existing.total + totalTime,
      );
    }

    pages = _cumulative(dailyPages);
    previousPages = _cumulative(priorDailyPages);
    habitSeconds = List.unmodifiable(habits.map(List<int>.unmodifiable));
    bookPace = List.unmodifiable([
      for (final entry in booksByTime.entries)
        if (entry.value.pages > 0)
          AnnualBookPace(
              book: entry.key,
              pages: entry.value.pages,
              mappedSeconds: entry.value.mapped,
              totalSeconds: entry.value.total),
    ]..sort((a, b) {
        final pace = b.pagesPerHour.compareTo(a.pagesPerHour);
        return pace == 0 ? a.book.title.compareTo(b.book.title) : pace;
      }));
  }

  final int year;
  late final List<int> pages, previousPages;
  late final List<List<int>> habitSeconds;
  late final List<AnnualBookPace> bookPace;

  static DateTime axisDate(int dayIndex) =>
      _axisStart.add(Duration(days: dayIndex));

  static int dayIndex(DateTime date) =>
      DateTime.utc(2000, date.month, date.day).difference(_axisStart).inDays;

  static List<int> _cumulative(List<int> daily) {
    var sum = 0;
    return List.unmodifiable(daily.map((pages) => sum += pages));
  }
}
