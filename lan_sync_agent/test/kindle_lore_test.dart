import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:test/test.dart';
import 'package:todo_lan_sync_agent/kindle_lore.dart';

void main() {
  late Directory vault;
  late File config;
  late File book;
  late File character;

  setUp(() async {
    vault = await Directory.systemTemp.createTemp('todo-lore-');
    final fichas = await Directory('${vault.path}/Fichas').create();
    book = await File(
      '${vault.path}/Libro.md',
    ).writeAsString('---\ncapitulo_actual: 1\n---\n# La expedición\n');
    character = await File('${fichas.path}/Íñigo Álvarez.md').writeAsString('''
---
tipo: personaje
aliases:
  - El Vigía
cargo: "[[Guardián|Capitán]]"
legión: "[[La Legión]]"
relaciones: ["[[Ari|Ariadna]]", "[[Brais]]"]
---
[[Índice|← Índice]]

![[retrato.png|180]]

Es **aliado** de [[Ari|Ariadna]] en el capítulo 7.
''');
    config = await File('${vault.path}/config.json').writeAsString(
      jsonEncode({
        'vault': vault.path,
        'libros': [
          {
            'id': 'expedicion',
            'nota': 'Libro.md',
            'fichas': ['Fichas'],
          },
        ],
      }),
    );
  });

  tearDown(() => vault.delete(recursive: true));

  Map<String, String> readDictionary(Map files) {
    final index = base64Decode(files['idx'] as String);
    final definitions = base64Decode(files['dict'] as String);
    final metadata = utf8.decode(base64Decode(files['ifo'] as String));
    final bytes = ByteData.sublistView(index);
    final result = <String, String>{};
    var cursor = 0;
    while (cursor < index.length) {
      final end = index.indexOf(0, cursor);
      final name = utf8.decode(index.sublist(cursor, end));
      final start = bytes.getUint32(end + 1);
      final length = bytes.getUint32(end + 5);
      result[name] = utf8.decode(definitions.sublist(start, start + length));
      cursor = end + 9;
    }
    expect(metadata, contains('bookname=Lore · La expedición\n'));
    expect(metadata, contains('wordcount=${result.length}\n'));
    expect(metadata, contains('idxfilesize=${index.length}\n'));
    return result;
  }

  test(
    'publica las fichas y los alias de Obsidian sin filtrar por capítulo',
    () async {
      final lore = KindleLore(config);
      final catalog = await lore.catalog();
      final pack = (catalog['books'] as List).single as Map;
      final cards = readDictionary(pack['files'] as Map);
      final card = cards['Íñigo Álvarez'];
      expect(cards['El Vigía'], '<p>Íñigo Álvarez</p>$card');
      expect(cards['Álvarez'], '<p>Íñigo Álvarez</p>$card');
      expect(
        card,
        contains('Es <strong>aliado</strong> de Ariadna en el capítulo 7.'),
      );
      expect(card, contains('Cargo: Capitán'));
      expect(card, contains('Legión: La Legión'));
      expect(card, contains('Alias: El Vigía'));
      expect(card, contains('Relaciones: Ariadna, Brais'));
      expect(card, isNot(contains('retrato')));
      final revision = catalog['revision'] as String;
      await book.writeAsString(
        '---\ncapitulo_actual: 99\n---\n# La expedición\n',
      );
      expect((await lore.catalog(revision)).containsKey('books'), isFalse);
      await character.writeAsString(
        '---\ntipo: personaje\n---\nTexto editado.',
      );
      expect((await lore.catalog(revision))['revision'], isNot(revision));
    },
  );

  test('cada libro exporta solo las carpetas configuradas', () async {
    await Directory('${vault.path}/Otra').create();
    await File(
      '${vault.path}/Otra/Brais.md',
    ).writeAsString('---\ntipo: personaje\n---\nOtra ficha.');
    final options = jsonDecode(await config.readAsString()) as Map;
    (options['libros'] as List).add({
      'id': 'otro',
      'nota': 'Libro.md',
      'fichas': ['Otra'],
    });
    await config.writeAsString(jsonEncode(options));
    final packs = (await KindleLore(config).catalog())['books'] as List;
    expect(packs.map((p) => p['id']), ['expedicion', 'otro']);
    expect(
      readDictionary(packs.first['files'] as Map),
      isNot(contains('Brais')),
    );
    expect(readDictionary(packs.last['files'] as Map), contains('Brais'));
  });

  test(
    'enlaza el destino de Obsidian y conserva los nombres sin ficha',
    () async {
      await Directory('${vault.path}/Fichas/Personajes').create();
      await File(
        '${vault.path}/Fichas/Personajes/Élia Mayor.md',
      ).writeAsString('---\ntipo: personaje\n---\nFicha de Élia.');
      await character.writeAsString('''
---
tipo: personaje
relaciones: ["[[Fichas/Personajes/Élia Mayor#Historia|Élia & compañía]]", "[[Brais]]"]
---
Guardián <del norte>.
''');
      final catalog = await KindleLore(config).catalog();
      final files = (catalog['books'] as List).single['files'] as Map;
      final metadata = utf8.decode(base64Decode(files['ifo'] as String));
      final cards = readDictionary(files);
      final card = cards['Íñigo Álvarez'];
      expect(metadata, contains('sametypesequence=h\n'));
      expect(card, contains('href="bword://%C3%89lia%20Mayor"'));
      expect(card, contains('Élia &amp; compañía</a>, Brais'));
      expect(card, contains('Guardián &lt;del norte&gt;.'));
      expect(card, isNot(contains('bword://Brais')));
      expect(card, isNot(contains('Íñigo Álvarez')));
      expect(cards['Álvarez'], contains('Íñigo Álvarez'));
      expect(cards['Élia Mayor'], contains('Ficha de Élia.'));
    },
  );

  test(
    'conserva la nota completa, sus propiedades y su formato sin imágenes',
    () async {
      final paragraph = List.filled(45, 'oración extensa').join(' ');
      await character.writeAsString('''
---
tipo: personaje
milenio: "31.º milenio"
armadura: Servoarmadura
número: 63
relaciones: ["[[Íñigo Álvarez]]"]
---

[[Indice|← Warhammer]]

![[retratos/íñigo.jpg|180]]

# Íñigo Álvarez

Primer párrafo. $paragraph. Fin de la introducción.

## Campaña

Segundo párrafo con **énfasis** y un [[Íñigo Álvarez|enlace interno]].

- Un hecho
- Otro hecho

> Una cita

| Fase | Detalle |
|---|---|
| Una | [[Íñigo Álvarez\\|Íñigo]] |

![Retrato adicional][retrato]

[retrato]: retrato-secundario.png

<img src="retrato-tercero.jpg">

Último párrafo %% inserción privada %% visible.
''');
      final pack =
          ((await KindleLore(config).catalog())['books'] as List).single;
      final card = readDictionary(pack['files'] as Map)['Íñigo Álvarez']!;
      expect(card, contains('Fin de la introducción.'));
      expect(card, contains('<h2>Campaña</h2>'));
      expect(card, contains('<strong>énfasis</strong>'));
      expect(card, contains('>enlace interno</a>'));
      expect(card, contains('<li>Otro hecho</li>'));
      expect(card, contains('<blockquote>'));
      expect(card, contains('<table>'));
      expect(card, contains('>Íñigo</a>'));
      expect(card, contains('Último párrafo'));
      expect(card, contains('Milenio: 31.º milenio'));
      expect(card, contains('Armadura: Servoarmadura'));
      expect(card, contains('Número: 63'));
      expect(card, isNot(contains('inserción privada')));
      expect(card, isNot(contains('retrato')));
      expect(card.indexOf('Primer párrafo'), lessThan(card.indexOf('Campaña')));
      expect(card.indexOf('← Warhammer'), greaterThan(card.indexOf('Último')));
    },
  );
}
