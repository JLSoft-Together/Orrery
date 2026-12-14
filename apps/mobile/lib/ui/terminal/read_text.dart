import 'dart:convert';
import 'dart:typed_data';

const int readMaxLines = 2000;

final RegExp _osc = RegExp(r'\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)?');
final RegExp _csi = RegExp(r'\x1b\[[0-?]*[ -/]*[@-~]?');
final RegExp _dcs = RegExp(r'\x1b[PX^_][^\x1b]*(?:\x1b\\)?');
final RegExp _charset = RegExp(r'\x1b[()*+][0-9A-Za-z]');
final RegExp _escOther = RegExp(r'\x1b[\x20-\x7e]?');
final RegExp _control = RegExp(r'[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]');
final RegExp _errorWord = RegExp(
  r'error|failed|panic|exception',
  caseSensitive: false,
);
final RegExp _blockStart = RegExp(r'^([-*+>#|]|\d+[.)]|```)');

String stripAnsi(String raw) {
  return raw
      .replaceAll(_osc, '')
      .replaceAll(_dcs, '')
      .replaceAll(_csi, '')
      .replaceAll(_charset, '')
      .replaceAll(_escOther, '');
}

List<String> cleanLines(String raw) {
  final text = stripAnsi(raw).replaceAll('\r\n', '\n');
  final out = <String>[];
  var blank = false;
  for (final row in text.split('\n')) {
    final parts = row.split('\r');
    var line = parts.last;
    if (line.isEmpty) {
      for (var i = parts.length - 2; i >= 0; i--) {
        if (parts[i].isNotEmpty) {
          line = parts[i];
          break;
        }
      }
    }
    line = line.replaceAll(_control, '').trimRight();
    if (line.isEmpty) {
      if (blank) continue;
      blank = true;
    } else {
      blank = false;
    }
    out.add(line);
  }
  while (out.isNotEmpty && out.first.isEmpty) {
    out.removeAt(0);
  }
  while (out.isNotEmpty && out.last.isEmpty) {
    out.removeLast();
  }
  return out;
}

List<String> reflowLines(List<String> lines, int cols) {
  if (cols < 8) return lines;
  final threshold = (cols * 0.9).floor();
  final out = <String>[];
  var i = 0;
  while (i < lines.length) {
    var cur = lines[i];
    var last = cur.length;
    i++;
    while (i < lines.length && last >= threshold && _joins(lines[i])) {
      cur = last >= cols ? '$cur${lines[i]}' : '$cur ${lines[i]}';
      last = lines[i].length;
      i++;
    }
    out.add(cur);
  }
  return out;
}

bool _joins(String next) {
  if (next.isEmpty) return false;
  if (next.startsWith(RegExp(r'\s'))) return false;
  return !_blockStart.hasMatch(next);
}

bool isErrorLine(String line) => _errorWord.hasMatch(line);

class ReadDoc {
  const ReadDoc(this.lines, this.errors);

  final List<String> lines;
  final List<int> errors;

  bool get isEmpty => lines.isEmpty;

  String get text => lines.join('\n');
}

ReadDoc buildReadDoc(String raw, {int cols = 0, int maxLines = readMaxLines}) {
  var lines = reflowLines(cleanLines(raw), cols);
  if (lines.length > maxLines) lines = lines.sublist(lines.length - maxLines);
  return ReadDoc(lines, [
    for (var i = 0; i < lines.length; i++)
      if (isErrorLine(lines[i])) i,
  ]);
}

ReadDoc buildReadDocFromBytes(
  Uint8List bytes, {
  int cols = 0,
  int maxLines = readMaxLines,
}) => buildReadDoc(
  utf8.decode(bytes, allowMalformed: true),
  cols: cols,
  maxLines: maxLines,
);

List<int> findLines(List<String> lines, String query) {
  final q = query.trim().toLowerCase();
  if (q.isEmpty) return const [];
  return [
    for (var i = 0; i < lines.length; i++)
      if (lines[i].toLowerCase().contains(q)) i,
  ];
}

int cyclePos(int count, int current, {bool forward = true}) {
  if (count <= 0) return -1;
  if (current < 0 || current >= count) return forward ? 0 : count - 1;
  final next = current + (forward ? 1 : -1);
  return (next + count) % count;
}
