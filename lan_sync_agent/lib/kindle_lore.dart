import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';
import 'package:markdown/markdown.dart' as md;
import 'package:path/path.dart' as p;
import 'package:yaml/yaml.dart';

part 'kindle_lore_markdown.dart';

/// Genera diccionarios de las carpetas configuradas en el agente local.
class KindleLore {
  KindleLore(this.config);

  final File config;

  Future<Map<String, dynamic>> catalog([String? knownRevision]) async {
    final books = await _books();
    final encoded = utf8.encode(jsonEncode(books));
    if (encoded.length > 1500000) {
      throw const FileSystemException(
        'Los diccionarios de lore son demasiado grandes.',
      );
    }
    final revision = sha256.convert(encoded).toString();
    return {
      'protocol_version': 1,
      'revision': revision,
      if (revision != knownRevision) 'books': books,
    };
  }

  Future<List<Map<String, dynamic>>> _books() async {
    if (!await config.exists()) return [];
    final options = jsonDecode(await config.readAsString()) as Map;
    final vault = Directory(options['vault'] as String).absolute.path;
    final packs = <Map<String, dynamic>>[];
    final ids = <String>{};

    for (final book in options['libros'] as List) {
      final id = book['id'] as String;
      if (!RegExp(r'^[a-z0-9][a-z0-9-]{0,47}$').hasMatch(id) || !ids.add(id)) {
        throw const FileSystemException(
          'El identificador del libro de lore no es válido.',
        );
      }
      final note = File(_within(vault, book['nota'] as String));
      final bookNote = await _note(note);
      final title = _clean(
        bookNote.$1['título']?.toString() ??
            RegExp(
              r'^# (.+)$',
              multiLine: true,
            ).firstMatch(bookNote.$2)?.group(1) ??
            p.basenameWithoutExtension(note.path),
      );
      final files = <String>{};
      for (final relative in book['fichas'] as List) {
        final directory = Directory(_within(vault, relative as String));
        await for (final entry in directory.list(
          recursive: true,
          followLinks: false,
        )) {
          if (entry is File && p.extension(entry.path).toLowerCase() == '.md') {
            files.add(entry.path);
          }
        }
      }
      final notes = <String, (String, Map, String)>{};
      for (final file in files.toList()..sort()) {
        final (properties, body) = await _note(File(file));
        final type = properties['tipo'];
        if (type is! String || type.trim().isEmpty) continue;
        final name = _clean(p.basenameWithoutExtension(file));
        final relative = p.relative(file, from: vault).replaceAll('\\', '/');
        notes[_linkPath(relative)] = (name, properties, body);
      }
      final namesByPath = {
        for (final entry in notes.entries) entry.key: entry.value.$1,
      };
      final namesByName = {
        for (final name in namesByPath.values) name.toLowerCase(): name,
      };
      final cards = <String, List<(String, String)>>{};
      for (final entry in notes.entries) {
        final (name, properties, body) = entry.value;
        final card = (
          name,
          _card(name, properties, body, (target) {
            if (target.startsWith('./') || target.startsWith('../')) {
              return namesByPath[_linkPath(
                p.posix.join(p.posix.dirname(entry.key), target),
              )];
            }
            return target.contains('/')
                ? namesByPath[_linkPath(target)]
                : namesByName[_linkPath(target)];
          }),
        );
        final words = <String>{name, ..._values(properties['aliases'])};
        if ((properties['tipo'] as String).toLowerCase() == 'personaje') {
          final parts = name.split(' ');
          if (parts.length > 1) {
            if (parts.first.length >= 4) words.add(parts.first);
            if (parts.last.length >= 4) words.add(parts.last);
          }
        }
        for (final word in words) {
          if (word.isEmpty || utf8.encode(word).length >= 256) continue;
          final matches = cards.putIfAbsent(word, () => []);
          if (!matches.contains(card)) matches.add(card);
        }
      }
      if (cards.isEmpty) continue;
      final name = 'Lore · $title';
      final filesByExtension = _starDict(name, cards);
      packs.add({
        'id': id,
        'name': name,
        'titles': {title, ..._values(bookNote.$1['aliases'])}.toList(),
        'revision': sha256
            .convert(utf8.encode(jsonEncode(filesByExtension)))
            .toString(),
        'files': filesByExtension,
      });
    }
    return packs;
  }
}

String _within(String vault, String relative) {
  final result = p.normalize(p.join(vault, relative));
  if (!p.isRelative(relative) || !p.isWithin(vault, result)) {
    throw const FileSystemException(
      'La fuente de lore debe estar dentro del vault.',
    );
  }
  return result;
}

Future<(Map, String)> _note(File file) async {
  final source = (await file.readAsString())
      .replaceAll('\r\n', '\n')
      .replaceFirst('\uFEFF', '');
  final header = RegExp(
    r'^---[ \t]*\n([\s\S]*?)\n---[ \t]*(?:\n|$)',
  ).firstMatch(source);
  if (header == null) return ({}, source);
  final properties = loadYaml(header.group(1)!);
  return (properties is Map ? properties : {}, source.substring(header.end));
}

final _wikiLink = RegExp(r'\[\[([^\[\]]+)\]\]');

String _clean(String markup) => markup
    .replaceAll(RegExp(r'!\[\[[^\]]+\]\]|!\[[^\]]*\]\([^)]*\)'), '')
    .replaceAllMapped(_wikiLink, (link) {
      final parts = link[1]!.replaceAll(r'\|', '|').split('|');
      return parts.length > 1
          ? parts.last
          : parts.first.split('#').first.split('/').last;
    })
    .replaceAllMapped(RegExp(r'\[([^\]]+)\]\([^)]*\)'), (m) => m[1]!)
    .replaceAll(RegExp(r'[*_\x60]|=='), '')
    .replaceAll(RegExp(r'[\s\x00-\x1f]+'), ' ')
    .trim();

Iterable<String> _propertyValues(dynamic property) =>
    (property is List ? property : [property]).whereType<String>();

List<String> _values(dynamic property) => _propertyValues(
  property,
).map(_clean).where((value) => value.isNotEmpty).toSet().toList();

const _escape = HtmlEscape(HtmlEscapeMode.element);

String _linkPath(String target) => p.posix
    .normalize(target.trim())
    .replaceFirst(RegExp(r'\.md$', caseSensitive: false), '')
    .toLowerCase();

Map<String, String> _starDict(
  String name,
  Map<String, List<(String, String)>> cards,
) {
  final keys = {for (final term in cards.keys) term: utf8.encode(term)};
  final words = keys.keys.toList()
    ..sort((a, b) => _compare(keys[a]!, keys[b]!, foldAscii: true));
  final index = BytesBuilder();
  final definitions = BytesBuilder();
  final offsets = <String, ByteData>{};
  for (final word in words) {
    final text = cards[word]!
        .map((card) {
          final (title, body) = card;
          return title.toLowerCase() == word.toLowerCase()
              ? body
              : '<p>${_escape.convert(title)}</p>$body';
        })
        .join('<hr/>');
    final location = offsets.putIfAbsent(text, () {
      final encoded = utf8.encode(text);
      final offset = definitions.length;
      definitions.add(encoded);
      return ByteData(8)
        ..setUint32(0, offset)
        ..setUint32(4, encoded.length);
    });
    index.add(keys[word]!);
    index.addByte(0);
    index.add(location.buffer.asUint8List());
  }
  final info =
      "StarDict's dict ifo file\nversion=2.4.2\n"
      'bookname=$name\nwordcount=${words.length}\nidxfilesize=${index.length}\n'
      'sametypesequence=h\nlang=es-es\n';
  return {
    'ifo': base64Encode(utf8.encode(info)),
    'idx': base64Encode(index.takeBytes()),
    'dict': base64Encode(definitions.takeBytes()),
  };
}

int _compare(List<int> a, List<int> b, {bool foldAscii = false}) {
  int fold(int byte) =>
      foldAscii && byte >= 65 && byte <= 90 ? byte + 32 : byte;
  for (var i = 0; i < a.length && i < b.length; i++) {
    final order = fold(a[i]).compareTo(fold(b[i]));
    if (order != 0) return order;
  }
  final length = a.length.compareTo(b.length);
  return length == 0 && foldAscii ? _compare(a, b) : length;
}
