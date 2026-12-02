part of 'kindle_lore.dart';

const _mainFields = {
  'tipo': 'Tipo',
  'cargo': 'Cargo',
  'legión': 'Legión',
  'organizaciones': 'Organizaciones',
  'unidad': 'Unidad',
  'aliases': 'Alias',
};

final _imageOrGallery = RegExp(
  r'\.(?:avif|bmp|gif|heic|ico|jpe?g|png|svg|tiff?|webp|base)$',
  caseSensitive: false,
);
final _rawImages = RegExp(
  r'''<(?:picture|svg)\b[^>]*>[\s\S]*?</(?:picture|svg)\s*>|<(?:img|image)\b(?:[^"'<>]|"[^"]*"|'[^']*')*>''',
  caseSensitive: false,
);
final _breadcrumb = RegExp(
  r'^[ \t]*\[\[[^\]\n]*\|←[^\]\n]*\]\][ \t]*$',
  multiLine: true,
);
final _markdownExtension = md.ExtensionSet(
  md.ExtensionSet.gitHubFlavored.blockSyntaxes,
  [md.StrikethroughSyntax()],
);

String? _entryUri(String? name) {
  if (name == null || name.isEmpty || utf8.encode(name).length >= 256) {
    return null;
  }
  return 'bword://${Uri.encodeComponent(name)}';
}

class _WikiSyntax extends md.InlineSyntax {
  _WikiSyntax(this.resolve) : super(r'!?\[\[([^\[\]\n]+)\]\]');

  final String? Function(String) resolve;

  @override
  bool onMatch(md.InlineParser parser, Match match) {
    final parts = match[1]!.replaceAll(r'\|', '|').split('|');
    final target = parts.first.trim();
    final path = target.split('#').first;
    if (match[0]!.startsWith('!') && _imageOrGallery.hasMatch(path)) {
      return true;
    }
    final label = parts.length > 1
        ? parts.last
        : (target.startsWith('#')
              ? target.substring(1)
              : p.posix.basename(target));
    if (label.isEmpty) return true;
    final text = _escape.convert(label);
    final href = _entryUri(resolve(path));
    parser.addNode(
      href == null
          ? md.Text(text)
          : (md.Element.text('a', text)..attributes['href'] = href),
    );
    return true;
  }
}

class _TextoHtml extends md.HtmlBlockSyntax {
  const _TextoHtml();

  @override
  md.Node parse(md.BlockParser parser) =>
      md.Text(_escape.convert(super.parse(parser).textContent));
}

class _SinImagenes extends md.HtmlRenderer {
  @override
  bool visitElementBefore(md.Element element) =>
      element.tag != 'img' && super.visitElementBefore(element);
}

String _label(String key) {
  final text = key.replaceAll('_', ' ').trim();
  if (text.isEmpty) return '';
  return _escape.convert(text[0].toUpperCase() + text.substring(1));
}

String _card(
  String name,
  Map properties,
  String body,
  String? Function(String) resolve,
) {
  final document = md.Document(
    extensionSet: _markdownExtension,
    blockSyntaxes: const [_TextoHtml()],
    inlineSyntaxes: [_WikiSyntax(resolve)],
  );
  final navigation = <String>[];
  final text = body
      .replaceAll(RegExp(r'%%[\s\S]*?%%'), '')
      .replaceAll(_rawImages, '')
      .replaceAllMapped(_breadcrumb, (match) {
        navigation.add(match[0]!);
        return '';
      });
  final nodes = document.parse(text);
  final title = _escape.convert(name.toLowerCase());
  final content = _SinImagenes().render(
    nodes.where((node) {
      if (node is! md.Element) return true;
      final text = node.textContent.trim();
      if (node.tag == 'h1' && text.toLowerCase() == title) return false;
      return node.tag != 'p' || text.isNotEmpty;
    }).toList(),
  );

  String inline(String text) => _SinImagenes().render(
    document.parseInline(text.replaceAll(_rawImages, '')),
  );

  String value(Object? item, {bool relation = false}) {
    if (item is List) {
      return item
          .map((entry) => value(entry, relation: relation))
          .where((entry) => entry.isNotEmpty)
          .toSet()
          .join(', ');
    }
    if (item is Map) {
      return item.entries
          .map(
            (entry) => '${_label(entry.key.toString())}: ${value(entry.value)}',
          )
          .join(', ');
    }
    if (item is bool) return item ? 'Sí' : 'No';
    if (item == null) return '';
    final text = item.toString().trim();
    if (relation && !_wikiLink.hasMatch(text)) {
      final href = _entryUri(resolve(text));
      if (href != null) return '<a href="$href">${_escape.convert(text)}</a>';
    }
    return inline(text);
  }

  String field(String label, Object? item) {
    final rendered = value(item);
    return rendered.isEmpty ? '' : '$label: $rendered';
  }

  String paragraph(Iterable<String> values) {
    final text = values.where((line) => line.isNotEmpty).join('<br/>');
    return text.isEmpty ? '' : '<p>$text</p>';
  }

  final attributes = paragraph(
    _mainFields.entries.map(
      (entry) => field(entry.value, properties[entry.key]),
    ),
  );
  final details = paragraph(
    properties.entries
        .where(
          (entry) =>
              entry.key is String &&
              !_mainFields.containsKey(entry.key) &&
              entry.key != 'relaciones',
        )
        .map(
          (entry) => field(
            entry.key == 'tags' ? 'Etiquetas' : _label(entry.key as String),
            entry.value,
          ),
        ),
  );
  final relations = value(properties['relaciones'], relation: true);
  return [
    attributes,
    content,
    details,
    if (relations.isNotEmpty) '<p>Relaciones: $relations</p>',
    paragraph(navigation.map(inline)),
  ].join();
}
