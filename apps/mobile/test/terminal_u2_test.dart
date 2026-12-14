import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/terminal/read_page.dart';
import 'package:orrery_remote/ui/terminal/read_text.dart';
import 'package:orrery_remote/ui/terminal/terminal_pane.dart';
import 'package:orrery_remote/ui/terminal/terminal_zoom.dart';
import 'package:xterm/xterm.dart';

import 'support/ui_fakes.dart';
import 'terminal_pane_test.dart' show bytes, paneInfo;

Future<Harness> _mount(
  WidgetTester tester, {
  FakeMachineApi? api,
  MemorySecureKv? kv,
  Size size = const Size(360, 740),
}) async {
  final h = Harness(
    api: api ?? FakeMachineApi(),
    viewState: view(ws: workspace([]), snapshot: dashboard()),
    linkState: linkReady,
    extraOverrides: [
      terminalFontPrefsProvider.overrideWithValue(
        TerminalFontPrefs(kv ?? MemorySecureKv()),
      ),
    ],
  );
  await h.pump(
    tester,
    Scaffold(
      body: TerminalPane(
        machineId: 'm1',
        tabKey: 't1',
        pane: paneInfo(pane('a', title: 'agent')),
      ),
    ),
    size: size,
  );
  await tester.pump(const Duration(milliseconds: 50));
  return h;
}

double _font(WidgetTester tester) =>
    tester.widget<TerminalView>(find.byType(TerminalView)).textStyle.fontSize;

Future<void> _pinch(WidgetTester tester, double spread) async {
  final center = tester.getCenter(find.byType(TerminalView));
  final a = await tester.startGesture(center - const Offset(20, 0));
  final b = await tester.startGesture(center + const Offset(20, 0));
  for (var i = 1; i <= 10; i++) {
    await a.moveTo(center - Offset(20.0 + i * spread, 0));
    await b.moveTo(center + Offset(20.0 + i * spread, 0));
    await tester.pump(const Duration(milliseconds: 16));
  }
  await a.up();
  await b.up();
  await tester.pump(const Duration(milliseconds: 400));
}

void main() {
  group('key bar', () {
    for (final width in [320.0, 360.0, 412.0]) {
      testWidgets('arrows and Enter are whole and fixed at ${width}dp', (
        tester,
      ) async {
        await _mount(tester, size: Size(width, 740));
        for (final id in ['up', 'down', 'left', 'right', 'enter']) {
          final rect = tester.getRect(find.byKey(ValueKey('key-$id')));
          expect(rect.right, lessThanOrEqualTo(width), reason: id);
          expect(rect.left, greaterThanOrEqualTo(0), reason: id);
          expect(rect.width, greaterThanOrEqualTo(44), reason: id);
          expect(rect.height, greaterThanOrEqualTo(44), reason: id);
        }
        final enter = tester.getRect(find.byKey(const ValueKey('key-enter')));
        final scroll = tester.getRect(
          find.byKey(const ValueKey('keys-scroll')),
        );
        expect(scroll.right, lessThan(enter.left));
        expect(tester.takeException(), isNull);
      });

      testWidgets('visible scroll keys are not cut at ${width}dp', (
        tester,
      ) async {
        await _mount(tester, size: Size(width, 740));
        final scroll = tester.getRect(
          find.byKey(const ValueKey('keys-scroll')),
        );
        for (final id in ['esc', 'tab', 'ctrl', 'alt', 'shift-tab', 'ctrl-c']) {
          final found = find.byKey(ValueKey('key-$id'));
          if (found.evaluate().isEmpty) continue;
          final r = tester.getRect(found);
          if (r.left >= scroll.right || r.right <= scroll.left) continue;
          expect(r.left, greaterThanOrEqualTo(scroll.left - 0.01), reason: id);
          expect(r.right, lessThanOrEqualTo(scroll.right + 0.01), reason: id);
        }
      });
    }

    testWidgets('scrolled keys are reachable and still send', (tester) async {
      final h = await _mount(tester);
      await tester.ensureVisible(find.byKey(const ValueKey('key-ctrl-c')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('key-ctrl-c')));
      await tester.pump();
      expect(h.api.inputs.map((b) => b.toList()).expand((x) => x), [3]);
    });

    testWidgets('arrows keep working while the list is scrolled', (
      tester,
    ) async {
      final h = await _mount(tester);
      await tester.drag(
        find.byKey(const ValueKey('keys-scroll')),
        const Offset(-300, 0),
      );
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('key-enter')));
      await tester.pump();
      expect(h.api.inputs, isNotEmpty);
    });
  });

  group('font zoom', () {
    testWidgets('pinch saves the font for the pane and it is restored', (
      tester,
    ) async {
      final kv = MemorySecureKv();
      final h = await _mount(tester, kv: kv);
      h.api.handles.single.ev.add({
        't': 'pty.resized',
        'stream': 1,
        'cols': 120,
        'rows': 30,
      });
      await tester.pump();
      final fit = _font(tester);
      await _pinch(tester, 6);
      final zoomed = _font(tester);
      expect(zoomed, greaterThan(fit));
      expect(zoomed, lessThanOrEqualTo(terminalUserMaxFont));
      final saved = kv.data[terminalFontKey('a')];
      expect(saved, isNotNull);
      expect(double.parse(saved!), closeTo(zoomed, 0.01));

      await tester.pumpWidget(const SizedBox());
      await tester.pump();
      final again = await _mount(tester, kv: kv);
      again.api.handles.single.ev.add({
        't': 'pty.resized',
        'stream': 1,
        'cols': 120,
        'rows': 30,
      });
      await tester.pump(const Duration(milliseconds: 50));
      expect(_font(tester), closeTo(zoomed, 0.01));
    });

    testWidgets('pinch in never goes below the fit font', (tester) async {
      final h = await _mount(tester);
      h.api.handles.single.ev.add({
        't': 'pty.resized',
        'stream': 1,
        'cols': 120,
        'rows': 30,
      });
      await tester.pump();
      final fit = _font(tester);
      await _pinch(tester, -1.5);
      expect(_font(tester), fit);
    });

    testWidgets('a stored font is clamped to the allowed range', (
      tester,
    ) async {
      final kv = MemorySecureKv()..data[terminalFontKey('a')] = '500';
      await _mount(tester, kv: kv);
      await tester.pump(const Duration(milliseconds: 50));
      expect(_font(tester), lessThanOrEqualTo(terminalUserMaxFont));
    });

    testWidgets('double tap forgets the saved font', (tester) async {
      final kv = MemorySecureKv();
      final h = await _mount(tester, kv: kv);
      h.api.handles.single.ev.add({
        't': 'pty.resized',
        'stream': 1,
        'cols': 120,
        'rows': 30,
      });
      await tester.pump();
      final center = tester.getCenter(find.byType(TerminalView));
      await _pinch(tester, 6);
      expect(kv.data[terminalFontKey('a')], isNotNull);
      await tester.tapAt(center);
      await tester.pump(const Duration(milliseconds: 60));
      await tester.tapAt(center);
      await tester.pump(const Duration(milliseconds: 100));
      expect(kv.data[terminalFontKey('a')], isNull);
    });
  });

  group('read mode', () {
    testWidgets('opens a plain text view and goes back in one tap', (
      tester,
    ) async {
      final api = FakeMachineApi()
        ..tail = bytes('\x1b[31mhello\x1b[0m world\r\nboom error here\r\n');
      await _mount(tester, api: api);
      await tester.tap(find.byKey(const ValueKey('read-open')));
      await tester.pumpAndSettle();
      expect(find.byType(ReadPage), findsOneWidget);
      expect(
        find.textContaining('hello world', findRichText: true),
        findsOneWidget,
      );
      expect(find.textContaining('\x1b', findRichText: true), findsNothing);
      await tester.tap(find.byKey(const ValueKey('read-back')));
      await tester.pumpAndSettle();
      expect(find.byType(ReadPage), findsNothing);
      expect(find.byType(TerminalView), findsOneWidget);
      expect(api.inputs, isEmpty);
      expect(api.commands, isEmpty);
    });

    testWidgets('empty tail shows the empty note', (tester) async {
      await _mount(tester);
      await tester.tap(find.byKey(const ValueKey('read-open')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('read-empty')), findsOneWidget);
      final copy = tester.widget<IconButton>(
        find.byKey(const ValueKey('read-copy')),
      );
      expect(copy.onPressed, isNull);
    });
  });

  group('ReadPage', () {
    Future<void> open(WidgetTester tester, String raw) async {
      final h = Harness(
        api: FakeMachineApi(),
        viewState: view(ws: workspace([]), snapshot: dashboard()),
        linkState: linkReady,
      );
      await h.pump(
        tester,
        ReadPage(doc: buildReadDoc(raw)),
        size: const Size(360, 740),
      );
    }

    String lines(int n) => List.generate(n, (i) => 'line $i').join('\n');

    testWidgets('search counts matches and steps through them', (tester) async {
      await open(tester, 'alpha\nbeta\nalpha two\ngamma');
      await tester.enterText(
        find.byKey(const ValueKey('read-search')),
        'alpha',
      );
      await tester.pump();
      expect(find.text('1 of 2'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('read-next')));
      await tester.pump();
      expect(find.text('2 of 2'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('read-next')));
      await tester.pump();
      expect(find.text('1 of 2'), findsOneWidget);
    });

    testWidgets('no match says so and disables the steppers', (tester) async {
      await open(tester, 'alpha');
      await tester.enterText(find.byKey(const ValueKey('read-search')), 'zzz');
      await tester.pump();
      expect(find.text('No match'), findsOneWidget);
      final next = tester.widget<IconButton>(
        find.byKey(const ValueKey('read-next')),
      );
      expect(next.onPressed, isNull);
    });

    testWidgets('jump to error scrolls to the latest error first', (
      tester,
    ) async {
      await open(
        tester,
        'error: first\n${lines(120)}\nfatal exception last\n${lines(5)}',
      );
      final scroll = tester.widget<SingleChildScrollView>(
        find.byKey(const ValueKey('read-scroll')),
      );
      expect(scroll.controller!.offset, 0);
      await tester.tap(find.byKey(const ValueKey('read-error')));
      await tester.pumpAndSettle();
      expect(scroll.controller!.offset, greaterThan(0));
      expect(
        find.textContaining('fatal exception last', findRichText: true),
        findsOneWidget,
      );
      await tester.tap(find.byKey(const ValueKey('read-error')));
      await tester.pumpAndSettle();
      expect(scroll.controller!.offset, closeTo(0, 1));
    });

    testWidgets('jump to error is off when there is no error line', (
      tester,
    ) async {
      await open(tester, 'all fine');
      final btn = tester.widget<IconButton>(
        find.byKey(const ValueKey('read-error')),
      );
      expect(btn.onPressed, isNull);
    });

    testWidgets('copy all puts the text on the clipboard', (tester) async {
      String? copied;
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async {
          if (call.method == 'Clipboard.setData') {
            copied = (call.arguments as Map)['text'] as String?;
          }
          return null;
        },
      );
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          SystemChannels.platform,
          null,
        ),
      );
      await open(tester, 'a\nb');
      await tester.tap(find.byKey(const ValueKey('read-copy')));
      await tester.pump();
      expect(copied, 'a\nb');
    });

    testWidgets('text is selectable', (tester) async {
      await open(tester, 'a\nb');
      expect(find.byType(SelectionArea), findsOneWidget);
    });
  });
}
