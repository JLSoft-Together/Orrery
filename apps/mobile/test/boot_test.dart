import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/boot.dart';
import 'package:orrery_remote/core/bootstrap/boot_errors.dart';
import 'package:orrery_remote/core/bootstrap/boot_failed_app.dart';
import 'package:orrery_remote/core/bootstrap/boot_retry.dart';

void main() {
  group('runBootSteps', () {
    test('all steps ok returns null', () async {
      final ran = <String>[];
      final failed = await runBootSteps([
        BootStep('a', const Duration(seconds: 1), () async => ran.add('a')),
        BootStep('b', const Duration(seconds: 1), () async => ran.add('b')),
      ]);
      expect(failed, isNull);
      expect(ran, ['a', 'b']);
    });

    test('required step over cap fails and stops the chain', () async {
      final ran = <String>[];
      final failed = await runBootSteps([
        BootStep(
          'slow',
          const Duration(milliseconds: 30),
          () => Completer<void>().future,
        ),
        BootStep('after', const Duration(seconds: 1), () async => ran.add('x')),
      ]);
      expect(failed, 'slow');
      expect(ran, isEmpty);
    });

    test('required step that throws fails', () async {
      final failed = await runBootSteps([
        BootStep('boom', const Duration(seconds: 1), () async {
          throw StateError('x');
        }),
      ]);
      expect(failed, 'boom');
    });

    test('optional step over cap does not fail boot', () async {
      final ran = <String>[];
      final failed = await runBootSteps([
        BootStep(
          'push',
          const Duration(milliseconds: 30),
          () => Completer<void>().future,
          required: false,
        ),
        BootStep('next', const Duration(seconds: 1), () async => ran.add('n')),
      ]);
      expect(failed, isNull);
      expect(ran, ['n']);
    });

    test('second attempt succeeds after the first timed out', () async {
      var attempt = 0;
      Future<String?> launch() => runBootSteps([
        BootStep('host', const Duration(milliseconds: 30), () {
          attempt++;
          return attempt == 1 ? Completer<void>().future : Future<void>.value();
        }),
      ]);
      expect(await launch(), 'host');
      expect(await launch(), isNull);
    });
  });

  group('boot error hooks', () {
    testWidgets('install returns true on platform error and restores', (
      tester,
    ) async {
      final before = FlutterError.onError;
      final handle = installBootErrorHooks();
      try {
        expect(FlutterError.onError, isNot(same(before)));
        final handled = WidgetsBinding.instance.platformDispatcher.onError!(
          StateError('secret'),
          StackTrace.current,
        );
        expect(handled, isTrue);
      } finally {
        handle.restore();
      }
      expect(FlutterError.onError, same(before));
    });

    test('router isolates a throwing sink', () {
      final seen = <String>[];
      final router = BootErrorRouter(
        sinks: [
          CallbackErrorSink((e, s, f, src) => throw StateError('sink')),
          CallbackErrorSink((e, s, f, src) => seen.add(src.name)),
        ],
        presentInDebug: false,
      );
      expect(router.onPlatformError(StateError('x'), StackTrace.current), true);
      expect(seen, ['platform']);
    });
  });

  group('BootFailedApp', () {
    testWidgets('retry button runs onRetry once while busy', (tester) async {
      final gate = Completer<void>();
      var calls = 0;
      await tester.pumpWidget(
        BootFailedApp(
          texts: const BootFailedTexts(retry: 'Thử lại'),
          onRetry: () {
            calls++;
            return gate.future;
          },
        ),
      );
      expect(find.text('Thử lại'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('boot_retry')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('boot_retry')));
      await tester.pump();
      expect(calls, 1);
      gate.complete();
      await tester.pump();
      expect(find.text('Thử lại'), findsOneWidget);
    });
  });

  test('openWithRetry gives up after tries', () async {
    var n = 0;
    final out = await openWithRetry<String>(
      () {
        n++;
        return Completer<String>().future;
      },
      timeout: const Duration(milliseconds: 20),
      gap: Duration.zero,
    );
    expect(out, isNull);
    expect(n, 2);
  });
}
