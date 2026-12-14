enum DiffKind { add, del, ctx, hunk }

class DiffLine {
  const DiffLine(this.kind, this.text, this.oldNo, this.newNo);

  final DiffKind kind;
  final String text;
  final int? oldNo;
  final int? newNo;
}

List<DiffLine> parseDiff(String text) {
  final lines = <DiffLine>[];
  var oldNo = 0;
  var newNo = 0;
  var inHunk = false;
  final header = RegExp(r'^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@');
  final source = text.endsWith('\n')
      ? text.substring(0, text.length - 1)
      : text;
  for (final raw in source.split('\n')) {
    final line = raw.endsWith('\r') ? raw.substring(0, raw.length - 1) : raw;
    final match = header.firstMatch(line);
    if (match != null) {
      oldNo = int.parse(match.group(1)!);
      newNo = int.parse(match.group(2)!);
      inHunk = true;
      lines.add(DiffLine(DiffKind.hunk, line, null, null));
      continue;
    }
    if (!inHunk || line.startsWith(r'\')) continue;
    if (line.startsWith('+')) {
      lines.add(DiffLine(DiffKind.add, line.substring(1), null, newNo++));
    } else if (line.startsWith('-')) {
      lines.add(DiffLine(DiffKind.del, line.substring(1), oldNo++, null));
    } else if (line.isNotEmpty || oldNo > 0) {
      final body = line.isEmpty ? '' : line.substring(1);
      lines.add(DiffLine(DiffKind.ctx, body, oldNo++, newNo++));
    }
  }
  return lines;
}

sealed class DiffRow {
  const DiffRow();
}

class LineRow extends DiffRow {
  const LineRow(this.line);

  final DiffLine line;
}

class HunkFoldRow extends DiffRow {
  const HunkFoldRow(this.start, this.count);

  final int start;
  final int count;
}

class FoldRow extends DiffRow {
  const FoldRow(this.start, this.count);

  final int start;
  final int count;
}

const int foldAbove = 12;
const int foldKeep = 3;

List<DiffRow> foldRows(List<DiffLine> lines, Set<int> open) {
  final rows = <DiffRow>[];
  var i = 0;
  while (i < lines.length) {
    if (lines[i].kind != DiffKind.ctx) {
      rows.add(LineRow(lines[i]));
      i++;
      continue;
    }
    var j = i;
    while (j < lines.length && lines[j].kind == DiffKind.ctx) {
      j++;
    }
    final run = j - i;
    if (run > foldAbove && !open.contains(i)) {
      final leading = i == 0 || lines[i - 1].kind == DiffKind.hunk;
      final trailing = j == lines.length;
      final head = leading ? 0 : foldKeep;
      final tail = trailing ? 0 : foldKeep;
      if (run - head - tail > 4) {
        for (var k = i; k < i + head; k++) {
          rows.add(LineRow(lines[k]));
        }
        rows.add(FoldRow(i, run - head - tail));
        for (var k = j - tail; k < j; k++) {
          rows.add(LineRow(lines[k]));
        }
        i = j;
        continue;
      }
    }
    for (var k = i; k < j; k++) {
      rows.add(LineRow(lines[k]));
    }
    i = j;
  }
  return rows;
}

const int hunkFoldAbove = 80;

class LineRef {
  const LineRef(this.old, this.no);

  final bool old;
  final int no;

  String get key => '${old ? 'o' : 'n'}$no';
}

LineRef? lineRef(DiffLine line) => switch (line.kind) {
  DiffKind.hunk => null,
  DiffKind.del => line.oldNo == null ? null : LineRef(true, line.oldNo!),
  _ => line.newNo == null ? null : LineRef(false, line.newNo!),
};

List<DiffRow> rowsFor(
  List<DiffLine> lines,
  Set<int> openCtx,
  Set<int> openHunks, {
  int hunkLimit = hunkFoldAbove,
}) {
  final rows = <DiffRow>[];
  var i = 0;
  while (i < lines.length) {
    if (lines[i].kind == DiffKind.hunk) {
      rows.add(LineRow(lines[i]));
      i++;
    }
    var j = i;
    while (j < lines.length && lines[j].kind != DiffKind.hunk) {
      j++;
    }
    final body = j - i;
    if (body > hunkLimit && !openHunks.contains(i)) {
      rows.add(HunkFoldRow(i, body));
    } else if (body > 0) {
      final local = {
        for (final o in openCtx)
          if (o >= i && o < j) o - i,
      };
      for (final row in foldRows(lines.sublist(i, j), local)) {
        rows.add(row is FoldRow ? FoldRow(row.start + i, row.count) : row);
      }
    }
    i = j;
  }
  return rows;
}
