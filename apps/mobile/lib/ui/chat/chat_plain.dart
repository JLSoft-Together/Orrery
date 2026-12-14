final RegExp _fence = RegExp(r'^\s*(```|~~~)[^\n]*$', multiLine: true);
final RegExp _image = RegExp(r'!\[([^\]]*)\]\([^)]*\)');
final RegExp _link = RegExp(r'\[([^\]]+)\]\([^)]*\)');
final RegExp _autoLink = RegExp(r'<(https?://[^>\s]+)>');
final RegExp _heading = RegExp(r'^\s{0,3}#{1,6}\s+', multiLine: true);
final RegExp _quote = RegExp(r'^\s{0,3}>\s?', multiLine: true);
final RegExp _bullet = RegExp(r'^\s*(?:[-*+]|\d{1,3}[.)])\s+', multiLine: true);
final RegExp _rule = RegExp(r'^\s*(?:[-*_]\s*){3,}$', multiLine: true);
final RegExp _code = RegExp(r'`+([^`]+)`+');
final RegExp _bold = RegExp(r'(\*\*|__)(?=\S)(.+?)(?<=\S)\1');
final RegExp _starItalic = RegExp(r'\*(?=\S)([^*]+?)(?<=\S)\*');
final RegExp _underItalic = RegExp(
  r'(?<![A-Za-z0-9_])_(?=\S)([^_]+?)(?<=\S)_(?![A-Za-z0-9_])',
);
final RegExp _strike = RegExp(r'~~(?=\S)(.+?)(?<=\S)~~');
final RegExp _space = RegExp(r'\s+');

String plainLine(String text) {
  var s = text;
  s = s.replaceAll(_fence, '');
  s = s.replaceAllMapped(_image, (m) => m[1] ?? '');
  s = s.replaceAllMapped(_link, (m) => m[1] ?? '');
  s = s.replaceAllMapped(_autoLink, (m) => m[1] ?? '');
  s = s.replaceAll(_rule, '');
  s = s.replaceAll(_heading, '');
  s = s.replaceAll(_quote, '');
  s = s.replaceAll(_bullet, '');
  s = s.replaceAllMapped(_code, (m) => m[1] ?? '');
  s = s.replaceAllMapped(_bold, (m) => m[2] ?? '');
  s = s.replaceAllMapped(_strike, (m) => m[1] ?? '');
  s = s.replaceAllMapped(_starItalic, (m) => m[1] ?? '');
  s = s.replaceAllMapped(_underItalic, (m) => m[1] ?? '');
  return s.replaceAll(_space, ' ').trim();
}

bool sameName(String a, String b) =>
    a.trim().toLowerCase() == b.trim().toLowerCase();
