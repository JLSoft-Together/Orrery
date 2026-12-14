import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/terminal/read_text.dart';
import 'package:orrery_remote/ui/terminal/terminal_zoom.dart';

void main() {
  group('stripAnsi', () {
    test('removes colors, cursor moves, OSC titles and charset codes', () {
      const raw =
          '\x1b[1;31mred\x1b[0m \x1b[2K\x1b[10;5H ok\x1b]0;title\x07 \x1b(B!\x1b]8;;http://x\x1b\\';
      expect(stripAnsi(raw), 'red  ok !');
    });

    test('keeps plain text and unicode', () {
      expect(stripAnsi('xin chào ─│╮'), 'xin chào ─│╮');
    });

    test('a cut escape at the end does not leave junk', () {
      expect(stripAnsi('abc\x1b[3'), 'abc');
      expect(stripAnsi('abc\x1b'), 'abc');
    });
  });

  group('cleanLines', () {
    test('crlf becomes lines and carriage return keeps the last write', () {
      expect(cleanLines('a\r\nprogress 10%\rprogress 90%\r\nb'), [
        'a',
        'progress 90%',
        'b',
      ]);
    });

    test('collapses blank runs and trims the edges', () {
      expect(cleanLines('\n\nx\n\n\n\ny   \n\n'), ['x', '', 'y']);
    });

    test('drops control characters but keeps tabs', () {
      expect(cleanLines('a\x07b\tc\x00'), ['ab\tc']);
    });

    test('empty input gives no lines', () {
      expect(cleanLines(''), isEmpty);
      expect(cleanLines('\x1b[2J\x1b[H'), isEmpty);
    });
  });

  group('reflowLines', () {
    test('joins a line that filled the width with the next sentence part', () {
      final lines = ['${'a' * 36} word', 'continues here', 'new para'];
      expect(reflowLines(lines, 42), [
        '${'a' * 36} word continues here',
        'new para',
      ]);
    });

    test('does not join lists, indents, blanks or short lines', () {
      final full = 'x' * 40;
      expect(reflowLines([full, '- item'], 40), [full, '- item']);
      expect(reflowLines([full, '  indented'], 40), [full, '  indented']);
      expect(reflowLines([full, '', 'next'], 40), [full, '', 'next']);
      expect(reflowLines(['short', 'next'], 40), ['short', 'next']);
    });

    test('a line exactly as wide as the screen joins with no space', () {
      expect(reflowLines(['a' * 20, 'bcd'], 20), ['${'a' * 20}bcd']);
    });

    test('tiny width leaves the lines alone', () {
      expect(reflowLines(['a', 'b'], 0), ['a', 'b']);
    });
  });

  group('error lines', () {
    test('matches error, failed, panic, exception in any case', () {
      for (final s in [
        'Error: x',
        'build FAILED',
        'thread panicked',
        'NullPointerException',
        '3 errors found',
      ]) {
        expect(isErrorLine(s), isTrue, reason: s);
      }
      expect(isErrorLine('all good'), isFalse);
    });

    test('buildReadDoc lists the error line indexes', () {
      final doc = buildReadDoc('ok\nerror: a\nfine\nFAILED b\n');
      expect(doc.lines, ['ok', 'error: a', 'fine', 'FAILED b']);
      expect(doc.errors, [1, 3]);
    });
  });

  group('buildReadDoc', () {
    test('keeps only the last 2000 lines', () {
      final raw = List.generate(2500, (i) => 'line $i').join('\n');
      final doc = buildReadDoc(raw);
      expect(doc.lines.length, readMaxLines);
      expect(doc.lines.first, 'line 500');
      expect(doc.lines.last, 'line 2499');
    });

    test('error indexes follow the trimmed list', () {
      final raw = [
        'error early',
        ...List.generate(2000, (i) => 'l$i'),
        'error late',
      ].join('\n');
      final doc = buildReadDoc(raw);
      expect(doc.lines.length, readMaxLines);
      expect(doc.errors, [readMaxLines - 1]);
    });

    test('bytes with a cut multibyte character do not throw', () {
      final bytes = utf8.encode('chào bạn\nok');
      final doc = buildReadDocFromBytes(bytes.sublist(2));
      expect(doc.lines.last, 'ok');
    });

    test('text joins the lines for copy', () {
      expect(buildReadDoc('a\nb').text, 'a\nb');
    });
  });

  group('search', () {
    test('findLines is case insensitive and ignores an empty query', () {
      final lines = ['Hello', 'world', 'HELLO again'];
      expect(findLines(lines, 'hello'), [0, 2]);
      expect(findLines(lines, '  '), isEmpty);
      expect(findLines(lines, 'zzz'), isEmpty);
    });

    test('cyclePos wraps both ways', () {
      expect(cyclePos(3, -1), 0);
      expect(cyclePos(3, -1, forward: false), 2);
      expect(cyclePos(3, 2), 0);
      expect(cyclePos(3, 0, forward: false), 2);
      expect(cyclePos(0, 0), -1);
    });
  });

  group('terminal font zoom', () {
    test('clampTerminalFont keeps min and max', () {
      expect(clampTerminalFont(3, 5), 5);
      expect(clampTerminalFont(99, 5), terminalUserMaxFont);
      expect(clampTerminalFont(12, 5), 12);
      expect(clampTerminalFont(double.nan, 5), 5);
      expect(clampTerminalFont(12, 40), 40);
    });

    test('pinchFont scales by the finger span and clamps', () {
      expect(pinchFont(10, 100, 150, 4), 15);
      expect(pinchFont(10, 100, 10, 4), 4);
      expect(pinchFont(10, 100, 9000, 4), terminalUserMaxFont);
      expect(pinchFont(10, 0, 50, 4), 10);
    });

    test('parseTerminalFont rejects junk', () {
      expect(parseTerminalFont('12.50'), 12.5);
      expect(parseTerminalFont(null), isNull);
      expect(parseTerminalFont('abc'), isNull);
      expect(parseTerminalFont('-3'), isNull);
      expect(parseTerminalFont('NaN'), isNull);
    });

    test('the key carries a version and the pane key', () {
      expect(terminalFontKey('p1'), 'term.font.v$terminalFontVersion.p1');
    });
  });
}
