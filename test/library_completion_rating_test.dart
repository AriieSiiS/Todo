import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_fonts/google_fonts.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:todo/app/todo_theme.dart';
import 'package:todo/application/state/todo_workspace.dart';
import 'package:todo/domain/models.dart';
import 'package:todo/presentation/shell/app_shell.dart';

void main() {
  late TodoWorkspace controller;

  setUp(() {
    GoogleFonts.config.allowRuntimeFetching = false;
    SharedPreferences.setMockInitialValues({});
  });
  tearDown(() => controller.dispose());

  Future<void> openLibrary(WidgetTester tester,
      {double? rating,
      LibraryItemType type = LibraryItemType.book,
      LibraryMediaType? mediaType,
      bool goals = false,
      List<LibraryItem> otrasObras = const [],
      Size tamano = const Size(1440, 1000),
      LibraryItemStatus status = LibraryItemStatus.inProgress}) async {
    final now = DateTime.now();
    controller = TodoWorkspace.createForTest(
        snapshot: AppStateSnapshot.fromJson({
      'libraryItems': [
        ...otrasObras.map((obra) => obra.toJson()),
        LibraryItem(
                id: 'libro-prueba',
                type: type,
                mediaType: mediaType,
                title: 'Una lectura de prueba',
                status: status,
                rating: rating,
                createdAt: now,
                updatedAt: now)
            .toJson()
      ],
      'libraryStatusView': status.name,
      'libraryAreaView': goals ? 'goals' : 'library',
      if (goals)
        'libraryGoals': [
          LibraryGoal(
                  id: 'proposito-prueba',
                  type: type,
                  title: 'Una lectura de prueba',
                  targetYear: now.year,
                  linkedLibraryItemId: 'libro-prueba',
                  createdAt: now,
                  updatedAt: now)
              .toJson(),
          for (final obra in otrasObras)
            LibraryGoal(
              id: 'proposito-${obra.id}',
              type: obra.type,
              title: obra.title,
              targetYear: now.year,
              linkedLibraryItemId: obra.id,
              createdAt: now,
              updatedAt: now,
            ).toJson(),
        ],
    }));
    tester.view.physicalSize = tamano;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    await tester.pumpWidget(MaterialApp(
        theme: buildTodoTheme(),
        home: Scaffold(
          body: ListenableBuilder(
            listenable: controller,
            builder: (context, _) => LibraryPage(controller: controller),
          ),
        )));
    await tester.pumpAndSettle();
  }

  Future<void> menuAction(WidgetTester tester, String action) async {
    await tester.tapAt(
        tester.getCenter(
            find.byKey(const ValueKey('library-cover-card-libro-prueba'))),
        buttons: kSecondaryMouseButton);
    await tester.pumpAndSettle();
    await tester.tap(find.text(action));
    await tester.pumpAndSettle();
  }

  Finder ratingField() => find.descendant(
      of: find.byType(AlertDialog), matching: find.byType(TextField));

  testWidgets('Recientes prioriza el estado y el avance frente a la portada',
      (tester) async {
    final dia = DateTime(2020, 11, 24);
    final alta = DateTime(2020, 11, 20);
    final vista = LibraryItem(
      id: 'vista',
      type: LibraryItemType.movieSeries,
      mediaType: LibraryMediaType.movie,
      title: 'Película vista',
      status: LibraryItemStatus.completed,
      completedDate: dia,
      createdAt: alta,
      updatedAt: dia.add(const Duration(hours: 22)),
    );
    final pendiente = vista.copyWith(
      id: 'pendiente',
      title: 'Película pendiente',
      status: LibraryItemStatus.pending,
      clearCompletedDate: true,
      updatedAt: dia.add(const Duration(hours: 6)),
    );
    final serie = pendiente.copyWith(
      id: 'serie',
      title: 'Serie empezada',
      mediaType: LibraryMediaType.series,
      status: LibraryItemStatus.inProgress,
      progressCurrent: 1,
      progressTotal: 10,
    );
    await openLibrary(tester, otrasObras: [vista, pendiente, serie]);
    double posicion(String id) =>
        tester.getTopLeft(find.byKey(ValueKey('library-recent-meta-$id'))).dy;

    expect(posicion('vista'), lessThan(posicion('pendiente')));
    controller.updateLibraryItem(
      pendiente.copyWith(coverUrl: 'portada-nueva.jpg'),
    );
    await tester.pumpAndSettle();
    expect(posicion('vista'), lessThan(posicion('pendiente')));

    controller.updateLibraryItemStatus(
      pendiente.id,
      LibraryItemStatus.completed,
      completedDate: dia,
    );
    await tester.pumpAndSettle();
    expect(posicion('pendiente'), lessThan(posicion('libro-prueba')));
    expect(
      controller.libraryItems
          .firstWhere((obra) => obra.id == pendiente.id)
          .completedDate,
      dia,
    );

    controller.updateLibraryItem(serie.copyWith(progressCurrent: 2));
    await tester.pumpAndSettle();
    expect(posicion('serie'), lessThan(posicion('pendiente')));
    controller.updateLibraryItem(
      vista.copyWith(note: 'Una nota añadida después de verla'),
    );
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(posicion('pendiente'), lessThan(posicion('vista')));
  });

  testWidgets(
      'la portada indica el estado con el borde y fecha al pasar el cursor',
      (tester) async {
    await openLibrary(tester, status: LibraryItemStatus.pending);
    await tester.tap(find.text('Todo'));
    await tester.pumpAndSettle();
    final card = find.byKey(const ValueKey('library-cover-card-libro-prueba'));
    Finder textOnCard(String text) =>
        find.descendant(of: card, matching: find.text(text));
    Color? border() =>
        ((tester.widget<AnimatedContainer>(card).foregroundDecoration
                    as BoxDecoration?)
                ?.border as Border?)
            ?.top
            .color;

    expect(textOnCard('Pendiente'), findsNothing);
    expect(border(), isNull);
    controller.updateLibraryItemStatus(
        'libro-prueba', LibraryItemStatus.inProgress);
    await tester.pumpAndSettle();
    expect(border(), const Color(0xFFE8A23B));
    expect(textOnCard('En curso'), findsNothing);

    final year = DateTime.now().year;
    controller.updateLibraryItemStatus(
        'libro-prueba', LibraryItemStatus.completed,
        completedDate: DateTime(year, 1, 1));
    await tester.pumpAndSettle();
    final date = textOnCard('1 ene $year');
    expect(border(), const Color(0xFF5F7F49));
    expect(date, findsNothing);
    final mouse = await tester.createGesture(kind: PointerDeviceKind.mouse);
    addTearDown(mouse.removePointer);
    await mouse.addPointer(location: const Offset(1, 1));
    await mouse.moveTo(tester.getCenter(card));
    await tester.pumpAndSettle();
    expect(date, findsOneWidget);
    await mouse.moveTo(const Offset(1, 1));
    await tester.pumpAndSettle();
    expect(date, findsNothing);
  });

  testWidgets('el selector tiene el tamaño de la fila y abre el menú debajo',
      (tester) async {
    await openLibrary(tester);
    await tester.tapAt(tester.getCenter(
        find.byKey(const ValueKey('library-cover-card-libro-prueba'))));
    await tester.pumpAndSettle();

    final selector =
        find.byKey(const ValueKey('library-detail-status-selector'));
    final selectorRect = tester.getRect(selector);
    expect(selectorRect.width, lessThan(160));
    final statusText =
        find.descendant(of: selector, matching: find.text('En curso'));
    expect(tester.widget<Text>(statusText).style?.fontSize, 13);

    await tester.tap(selector);
    await tester.pumpAndSettle();
    final pending = find.widgetWithText(MenuItemButton, 'Pendiente');
    final menuRect = tester.getRect(pending);
    expect((menuRect.left - selectorRect.left).abs(), lessThanOrEqualTo(20));
    expect(menuRect.top, greaterThanOrEqualTo(selectorRect.bottom - 4));
    expect(tester.takeException(), isNull);
  });

  testWidgets('el estado se cambia desde la ficha sin abrir el editor',
      (tester) async {
    await openLibrary(tester, rating: 3.5);
    await tester.tapAt(tester.getCenter(
        find.byKey(const ValueKey('library-cover-card-libro-prueba'))));
    await tester.pumpAndSettle();

    final selector =
        find.byKey(const ValueKey('library-detail-status-selector'));
    expect(selector, findsOneWidget);
    await tester.tap(selector);
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(MenuItemButton, 'Pendiente'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.status, LibraryItemStatus.pending);
    expect(controller.libraryItems.single.completedDate, isNull);
    expect(selector, findsOneWidget);
    expect(find.byType(Dialog), findsOneWidget);

    await tester.tap(selector);
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(MenuItemButton, 'Completado'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(controller.libraryItems.single.completedDate, isNotNull);
    expect(find.text('Valorar libro'), findsNothing);
    expect(selector, findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('completar desde la ficha ofrece valorar el libro sin nota',
      (tester) async {
    await openLibrary(tester);
    await tester.tapAt(tester.getCenter(
        find.byKey(const ValueKey('library-cover-card-libro-prueba'))));
    await tester.pumpAndSettle();
    await tester
        .tap(find.byKey(const ValueKey('library-detail-status-selector')));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(MenuItemButton, 'Completado'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(find.text('Valorar libro'), findsOneWidget);
    await tester.tap(find.text('Ahora no'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('library-detail-status-selector')),
        findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('completar un libro sin nota pide y guarda la valoración decimal',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Marcar como completado');
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(find.text('Valorar libro'), findsOneWidget);
    await tester.enterText(ratingField(), '4,5');
    await tester.tap(find.text('Guardar valoración'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.rating, 4.5);
    expect(find.text('Valorar libro'), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('no deja escribir una nota mayor de cinco', (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Marcar como completado');
    await tester.enterText(ratingField(), '4');
    await tester.enterText(ratingField(), '45');
    expect((tester.widget<TextField>(ratingField()).controller!.text), '4');
    await tester.enterText(ratingField(), '5,5');
    expect((tester.widget<TextField>(ratingField()).controller!.text), '4');
  });

  testWidgets('posponer la valoración conserva el libro completado',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Marcar como completado');
    await tester.tap(find.text('Ahora no'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(controller.libraryItems.single.completedDate, isNotNull);
    expect(controller.libraryItems.single.rating, isNull);
    expect(tester.takeException(), isNull);
  });

  for (final rating in [0.0, 3.5]) {
    testWidgets('un libro con nota $rating no vuelve a pedir valoración',
        (tester) async {
      await openLibrary(tester, rating: rating);
      await menuAction(tester, 'Marcar como completado');
      expect(find.text('Valorar libro'), findsNothing);
      expect(
          controller.libraryItems.single.status, LibraryItemStatus.completed);
      expect(controller.libraryItems.single.rating, rating);
      expect(tester.takeException(), isNull);
    });
  }

  testWidgets('al completar una película sin nota se abre la valoración',
      (tester) async {
    await openLibrary(tester,
        type: LibraryItemType.movieSeries, mediaType: LibraryMediaType.movie);
    await menuAction(tester, 'Marcar como completado');
    expect(find.text('Valorar película'), findsOneWidget);
    await tester.enterText(ratingField(), '4,5');
    await tester.tap(find.text('Guardar valoración'));
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(controller.libraryItems.single.rating, 4.5);
  });

  testWidgets('terminar una serie conserva su flujo actual', (tester) async {
    await openLibrary(tester,
        type: LibraryItemType.movieSeries, mediaType: LibraryMediaType.series);
    await menuAction(tester, 'Marcar como completado');
    expect(find.byType(AlertDialog), findsNothing);
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(tester.takeException(), isNull);
  });

  testWidgets('la nota debe estar entre cero y cinco y admite punto',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Marcar como completado');
    for (final value in ['6', '-1', 'NaN', 'texto', '']) {
      await tester.enterText(ratingField(), value);
      await tester.tap(find.text('Guardar valoración'));
      await tester.pumpAndSettle();
      expect(find.text('Introduce una nota entre 0 y 5.'), findsOneWidget);
      expect(controller.libraryItems.single.rating, isNull);
    }
    await tester.enterText(ratingField(), '3.5');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(controller.libraryItems.single.rating, 3.5);
    expect(tester.takeException(), isNull);
  });

  testWidgets('completar desde la ficha también solicita una nota',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Editar');
    final status = find.byType(DropdownButtonFormField<LibraryItemStatus>);
    await tester.ensureVisible(status);
    await tester.tap(status);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Completado').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Guardar'));
    await tester.pumpAndSettle();
    expect(find.text('Valorar libro'), findsOneWidget);
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(tester.takeException(), isNull);
  });

  testWidgets('editar un libro ya completado sin nota no repite el aviso',
      (tester) async {
    await openLibrary(tester, status: LibraryItemStatus.completed);
    await menuAction(tester, 'Editar');
    await tester.tap(find.text('Guardar'));
    await tester.pumpAndSettle();
    expect(find.text('Valorar libro'), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('la nota escrita en la ficha evita un segundo diálogo',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Editar');
    final status = find.byType(DropdownButtonFormField<LibraryItemStatus>);
    await tester.ensureVisible(status);
    await tester.tap(status);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Completado').last);
    await tester.pumpAndSettle();
    final rating = find.byWidgetPredicate((widget) =>
        widget is TextField && widget.decoration?.hintText == 'Ej. 4,5');
    await tester.ensureVisible(rating);
    await tester.enterText(rating, '4');
    await tester.tap(find.text('Guardar'));
    await tester.pumpAndSettle();
    expect(find.text('Valorar libro'), findsNothing);
    expect(controller.libraryItems.single.rating, 4);
    expect(tester.takeException(), isNull);
  });

  testWidgets('guardar la valoración conserva otros cambios recientes',
      (tester) async {
    await openLibrary(tester);
    await menuAction(tester, 'Marcar como completado');
    controller.updateLibraryItem(controller.libraryItems.single.copyWith(
        note: 'Una nota añadida mientras se valora el libro.',
        reading: LibraryReading(
            progress: .85,
            observedAt: 1792843200,
            page: '850',
            totalPages: 1000,
            position: '/p[850]',
            documents: const [
              'libro-prueba'
            ],
            cursors: const {},
            quotes: const [
              {
                'id': 'cita',
                'text': 'Una cita que debe conservarse.',
                'observed_at': 1792843200
              }
            ])));
    await tester.enterText(ratingField(), '4');
    await tester.tap(find.text('Guardar valoración'));
    await tester.pumpAndSettle();
    final item = controller.libraryItems.single;
    expect(item.rating, 4);
    expect(item.note, 'Una nota añadida mientras se valora el libro.');
    expect(item.reading?.progress, .85);
    expect(
        item.reading?.quotes.single['text'], 'Una cita que debe conservarse.');
    expect(tester.takeException(), isNull);
  });

  testWidgets('completar un propósito de lectura también solicita una nota',
      (tester) async {
    await openLibrary(tester, goals: true);
    await menuAction(tester, 'Marcar como completado');
    expect(controller.libraryGoals.single.isCompleted, isTrue);
    expect(controller.libraryItems.single.status, LibraryItemStatus.completed);
    expect(find.text('Valorar libro'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('diez portadas de Propósitos caben sin desplazamiento',
      (tester) async {
    final hoy = DateTime.now();
    final obras = List.generate(
      9,
      (indice) => LibraryItem(
        id: 'libro-$indice',
        type: LibraryItemType.book,
        title: 'Lectura $indice',
        status: LibraryItemStatus.pending,
        createdAt: hoy,
        updatedAt: hoy,
      ),
    );
    await openLibrary(
      tester,
      goals: true,
      otrasObras: obras,
      tamano: const Size(1778, 1048),
    );
    final cuadricula = find.byType(GridView);
    final desplazamiento = find.descendant(
      of: cuadricula,
      matching: find.byType(Scrollable),
    );
    final posicion = tester.state<ScrollableState>(desplazamiento).position;
    expect(posicion.maxScrollExtent, 0);
    final area = tester.getRect(cuadricula);
    for (final id in ['libro-prueba', ...obras.map((obra) => obra.id)]) {
      final tarjeta =
          tester.getRect(find.byKey(ValueKey('library-cover-card-$id')));
      expect(tarjeta.top, greaterThanOrEqualTo(area.top));
      expect(tarjeta.bottom, lessThanOrEqualTo(area.bottom));
    }

    tester.view.physicalSize = const Size(1778, 820);
    await tester.pumpAndSettle();
    expect(posicion.maxScrollExtent, greaterThan(0));
  });

  testWidgets('Propósitos comparte la ficha y las acciones de Biblioteca',
      (tester) async {
    await openLibrary(tester, goals: true, status: LibraryItemStatus.pending);
    final cover = find.byKey(const ValueKey('library-cover-card-libro-prueba'));
    await tester.tapAt(tester.getCenter(cover));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('library-detail-status-selector')),
        findsOneWidget);
    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    await menuAction(tester, 'Marcar como en curso');
    expect(controller.libraryItems.single.status, LibraryItemStatus.inProgress);
    expect(controller.libraryGoals.single.isCompleted, isFalse);
    await menuAction(tester, 'Borrar');
    final dialog = find.byType(AlertDialog);
    expect(find.text('Borrar propósito'), findsOneWidget);
    await tester
        .tap(find.descendant(of: dialog, matching: find.text('Borrar')));
    await tester.pumpAndSettle();
    expect(controller.libraryGoals, isEmpty);
    expect(controller.libraryItems.single.id, 'libro-prueba');
  });

  testWidgets('el menú de Propósitos añade al año elegido y filtra por estado',
      (tester) async {
    await openLibrary(tester, goals: true, status: LibraryItemStatus.pending);
    final cover = find.byKey(const ValueKey('library-cover-card-libro-prueba'));
    await tester.tap(find.text('En curso'));
    await tester.pumpAndSettle();
    expect(cover, findsNothing);
    await tester.tap(find.text('Todo'));
    await tester.pumpAndSettle();
    expect(cover, findsOneWidget);
    final nextYear = DateTime.now().year + 1;
    await tester.tap(find.byKey(ValueKey('library-year-$nextYear')));
    await tester.pumpAndSettle();
    expect(cover, findsNothing);
    final empty = find.text('No hay contenido para este filtro.');
    await tester.tapAt(tester.getCenter(empty), buttons: kSecondaryMouseButton);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Añadir libro'));
    await tester.pumpAndSettle();
    expect(find.text('Añadir propósito'), findsWidgets);
    final titleField = find.byWidgetPredicate((widget) =>
        widget is TextField &&
        widget.decoration?.hintText == 'Ej. El Priorato del Naranjo');
    await tester.enterText(titleField, 'Lectura del próximo año');
    await tester.tap(find.widgetWithText(FilledButton, 'Añadir'));
    await tester.pumpAndSettle();
    final added = controller.libraryGoals.singleWhere(
      (goal) => goal.title == 'Lectura del próximo año',
    );
    expect(added.targetYear, nextYear);
    expect(added.type, LibraryItemType.book);
    expect(
        find.byKey(ValueKey('library-cover-card-${added.linkedLibraryItemId}')),
        findsOneWidget);
  });

  testWidgets('las filas de Propósitos ofrecen el mismo menú que las portadas',
      (tester) async {
    await openLibrary(tester, goals: true, status: LibraryItemStatus.pending);
    await tester.tap(find.byTooltip('Vista por columnas'));
    await tester.pumpAndSettle();
    final row = find.text('Una lectura de prueba').first;
    await tester.tapAt(tester.getCenter(row), buttons: kSecondaryMouseButton);
    await tester.pumpAndSettle();
    expect(find.text('Abrir páginas'), findsOneWidget);
    expect(find.text('Marcar como en curso'), findsOneWidget);
    expect(find.text('Editar'), findsOneWidget);
    expect(find.text('Borrar'), findsOneWidget);
  });
}
