import 'dart:io';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:todo/app/todo_theme.dart';
import 'package:todo/application/state/todo_workspace.dart';
import 'package:todo/domain/models.dart';
import 'package:todo/presentation/shell/app_shell.dart';

void main() {
  final colecciones = Coleccion.desdeJson(
    File('assets/colecciones/colecciones.json').readAsStringSync(),
  );

  testWidgets('la portada de una película enlazada se actualiza en Colecciones',
      (tester) async {
    SharedPreferences.setMockInitialValues({});
    tester.view.physicalSize = const Size(1440, 1000);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    final ctrl = TodoWorkspace.createForTest();
    addTearDown(ctrl.dispose);
    ctrl.setLibraryAreaView(LibraryAreaView.collections);
    const original = 'assets/colecciones/portadas/dune-dune-2021.jpg';
    const nueva = 'assets/colecciones/portadas/dune-dune-parte-dos.jpg';
    final item = ctrl.createLibraryItem(
      type: LibraryItemType.movieSeries,
      title: 'Dune (2021)',
      coverUrl: original,
    );
    ctrl.linkLibraryItemsToCatalog({
      item.id: ['dune/dune-2021']
    });
    // Las versiones anteriores guardaban la ruta de la obra elegida.
    ctrl.setCollectionWorkEdit('dune/portada', {'coverUrl': original});
    await tester.pumpWidget(MaterialApp(
      theme: ThemeData(extensions: const [
        TodoVisuals(
          backgroundStart: Colors.white,
          backgroundEnd: Colors.white,
          pageSurface: Colors.white,
          pageBorder: Colors.grey,
          sidebar: Colors.white,
          sidebarAccent: Colors.green,
          panel: Colors.white,
          panelAlt: Colors.white,
          panelBorder: Colors.grey,
          textStrong: Colors.black,
          textMuted: Colors.blueGrey,
          accent: Colors.green,
          accentAlt: Colors.blue,
          success: Colors.green,
          danger: Colors.red,
          cut: 12,
        ),
      ]),
      home: Scaffold(
        body: ListenableBuilder(
          listenable: ctrl,
          builder: (context, child) => LibraryPage(controller: ctrl),
        ),
      ),
    ));
    await tester.runAsync(() async {
      await precacheImage(
          const AssetImage(original), tester.element(find.byType(LibraryPage)));
    });
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).first, 'Dune');
    await tester.pumpAndSettle();
    final tarjeta = find.byKey(const ValueKey('colecciones-dune'));
    expect(tarjeta, findsOneWidget);
    String portada(Finder destino) {
      final image = tester.widget<Image>(
        find.descendant(of: destino, matching: find.byType(Image)).first,
      );
      final provider = image.image;
      return ((provider is ResizeImage ? provider.imageProvider : provider)
              as AssetImage)
          .assetName;
    }

    expect(portada(tarjeta), original);
    ctrl.updateLibraryItem(ctrl.libraryItems.single.copyWith(coverUrl: nueva));
    await tester.pumpAndSettle();
    expect(portada(tarjeta), nueva);

    await tester.tapAt(tester.getCenter(tarjeta),
        buttons: kSecondaryMouseButton);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cambiar portada'));
    await tester.pumpAndSettle();
    expect(find.text('Pegar imagen'), findsOneWidget);
    final pelicula = find.byKey(const ValueKey('coleccion-portada-dune-2021'));
    await tester.ensureVisible(pelicula);
    expect(portada(pelicula), nueva);
    await tester.tap(pelicula);
    await tester.pumpAndSettle();
    expect(ctrl.visibilitySettings.collectionWorkEdits['dune/portada'],
        {'workKey': 'dune/dune-2021'});
    ctrl.updateLibraryItem(
        ctrl.libraryItems.single.copyWith(coverUrl: original));
    await tester.pumpAndSettle();
    expect(portada(tarjeta), original);
    final portadaPropia =
        colecciones.singleWhere((c) => c.id == 'persona').obras.first.coverUrl!;
    ctrl.setCollectionWorkEdit('dune/portada', {'coverUrl': portadaPropia});
    ctrl.updateLibraryItem(ctrl.libraryItems.single.copyWith(coverUrl: nueva));
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(portada(tarjeta), portadaPropia);
  });

  test('el catálogo tiene la saga Persona completa y sin repetidos', () {
    final persona = colecciones.singleWhere((c) => c.id == 'persona');

    expect(persona.grupos.map((grupo) => grupo.nombre),
        ['Saga principal', 'Spin-offs']);
    expect(persona.obras.map((obra) => obra.id).toSet(),
        hasLength(persona.obras.length));
    expect(persona.obras.map((obra) => obra.title),
        containsAll(['Persona 3 Reload', 'Persona 5 Royal', 'Persona 6']));
  });

  test('cada obra llega lista para la Biblioteca y con portada real', () {
    for (final coleccion in colecciones) {
      for (final obra in coleccion.obras) {
        expect(File(obra.coverUrl!).existsSync(), isTrue, reason: obra.title);
        expect(obra.status, LibraryItemStatus.pending);
        expect(obra.note, isNotEmpty, reason: obra.title);
        expect(obra.genre, isNotEmpty, reason: obra.title);
      }
    }
  });

  test('cada colección tiene obras únicas', () {
    expect(colecciones.map((coleccion) => coleccion.id).toSet(),
        hasLength(colecciones.length));
    for (final coleccion in colecciones) {
      expect(coleccion.obras.map((obra) => obra.id).toSet(),
          hasLength(coleccion.obras.length),
          reason: coleccion.nombre);
    }
  });

  test('las obras quitadas se guardan y se pueden recuperar', () {
    final controller = TodoWorkspace.createForTest();

    controller.setCollectionWorkHidden('persona/persona-3', true);
    final copia = AppVisibilitySettings.fromJson(
      controller.visibilitySettings.toJson(),
    );
    expect(copia.hiddenCollectionWorks, ['persona/persona-3']);

    controller.setSectionVisible(AppSection.recipes, false);
    expect(controller.visibilitySettings.hiddenCollectionWorks,
        ['persona/persona-3'],
        reason: 'ocultar una sección no debe perder las obras quitadas');

    controller.setCollectionWorkHidden('persona/persona-3', false);
    expect(controller.visibilitySettings.hiddenCollectionWorks, isEmpty);
  });

  test('los tomos leídos de un manga se guardan en su ficha', () {
    final item = LibraryItem.fromJson({
      'id': 'manga',
      'type': 'book',
      'title': 'Dig It',
      'readVolumes': [1, 2],
      'currentVolume': 3,
    });
    expect(item.readVolumes, [1, 2]);
    expect(item.currentVolume, 3);
    final otra = LibraryItem.fromJson(item.toJson());
    expect(otra.readVolumes, [1, 2]);
    expect(otra.currentVolume, 3);
    final sinLeer = item.copyWith(readVolumes: [], clearCurrentVolume: true);
    expect(sinLeer.toJson().containsKey('readVolumes'), isFalse);
    expect(sinLeer.currentVolume, isNull);
  });

  test('los tomos de un manga pertenecen a su serie', () {
    final gachiakuta = colecciones.singleWhere((c) => c.id == 'gachiakuta');
    final tomos = gachiakuta.grupos.first.obras;
    expect(tomos, hasLength(16));
    expect(tomos.every((t) => t.collectionName == 'Gachiakuta'), isTrue);
    expect(tomos.map((t) => t.collectionNumber),
        [for (var i = 1; i <= 16; i++) i]);
  });

  test('las fichas se enlazan con su obra del catálogo por identificador', () {
    final dune = colecciones.singleWhere((c) => c.id == 'dune');
    final pelicula = dune.obras.singleWhere((o) => o.id == 'dune-2021');
    expect(pelicula.catalogKeys, ['dune/dune-2021']);

    final controller = TodoWorkspace.createForTest();
    final item = controller.createLibraryItem(
      type: LibraryItemType.movieSeries,
      title: 'Mi Dune',
      status: LibraryItemStatus.pending,
    );
    final antes = controller.libraryItems.single.updatedAt;
    controller.linkLibraryItemsToCatalog({
      item.id: ['dune/dune-2021'],
    });
    final enlazado = controller.libraryItems.single;
    expect(enlazado.catalogKeys, ['dune/dune-2021']);
    expect(enlazado.updatedAt, antes,
        reason: 'enlazar no debe cambiar el orden de Recientes');
    expect(
      LibraryItem.fromJson(enlazado.toJson()).catalogKeys,
      ['dune/dune-2021'],
    );
  });

  test('los cambios propios de una obra del catálogo se guardan', () {
    final controller = TodoWorkspace.createForTest();
    controller.setCollectionWorkEdit('souls/demons-souls', {'title': 'Otro'});
    final copia = AppVisibilitySettings.fromJson(
      controller.visibilitySettings.toJson(),
    );
    expect(copia.collectionWorkEdits['souls/demons-souls'], {'title': 'Otro'});
    controller.setCollectionWorkHidden('persona/persona-3', true);
    expect(controller.visibilitySettings.collectionWorkEdits, isNotEmpty,
        reason: 'quitar una obra no debe perder los cambios propios');
  });

  test('al disolver una colección sus fichas pierden la saga', () {
    final controller = TodoWorkspace.createForTest();
    controller.createLibraryItem(
      type: LibraryItemType.movieSeries,
      title: 'Sinister',
      status: LibraryItemStatus.completed,
      collectionName: 'Sinister',
      collectionNumber: 1,
      showCollectionNumber: true,
    );
    controller.createLibraryItem(
      type: LibraryItemType.game,
      title: 'Dark Souls III',
      collectionName: 'Dark Souls',
      universeName: 'Souls',
    );
    final antes = controller.libraryItems.first.updatedAt;
    controller.dissolveLibraryCollections(['Sinister']);
    final sinister =
        controller.libraryItems.singleWhere((i) => i.title == 'Sinister');
    expect(sinister.collectionName, isNull);
    expect(sinister.collectionNumber, isNull);
    expect(sinister.updatedAt, antes);
    final souls =
        controller.libraryItems.singleWhere((i) => i.title == 'Dark Souls III');
    expect(souls.collectionName, 'Dark Souls');
    expect(souls.universeName, 'Souls');
  });

  test('Warhammer 40.000 incluye La Herejía de Horus y Eisenhorn sin copiarlas',
      () {
    final warhammer = colecciones.singleWhere((c) => c.id == 'warhammer-40000');
    final herejia =
        colecciones.singleWhere((c) => c.id == 'la-herejia-de-horus');
    final eisenhorn = colecciones.singleWhere((c) => c.id == 'eisenhorn');
    for (final obra in [...herejia.obras, ...eisenhorn.obras]) {
      expect(warhammer.obras.any((o) => identical(o, obra)), isTrue,
          reason: obra.title);
    }
    expect(warhammer.grupos.map((g) => g.nombre),
        containsAll(['La Herejía de Horus', 'Inquisidor Eisenhorn', 'Juegos']));
    final horus =
        warhammer.obras.firstWhere((o) => o.title.startsWith('Horus'));
    expect(horus.catalogKeys.single, startsWith('la-herejia-de-horus/'));
  });

  test('cada universo incluye sus colecciones y estas siguen existiendo', () {
    Coleccion col(String id) => colecciones.singleWhere((c) => c.id == id);
    bool contiene(Coleccion c, LibraryItem obra) =>
        c.obras.any((o) => identical(o, obra));
    for (final obra in col('hercules-poirot').obras) {
      expect(contiene(col('agatha-christie'), obra), isTrue,
          reason: obra.title);
    }
    final tarantino = col('quentin-tarantino');
    for (final obra in col('kill-bill').obras) {
      expect(tarantino.obras.where((o) => identical(o, obra)), hasLength(1),
          reason: obra.title);
    }
    expect(col('kill-bill').obras, hasLength(3));
    expect(col('hercules-poirot').obras, isNotEmpty);
    // Ninguna obra aparece dos veces en una colección.
    for (final c in colecciones) {
      expect(Set<LibraryItem>.identity()..addAll(c.obras),
          hasLength(c.obras.length),
          reason: c.nombre);
    }
  });
}
