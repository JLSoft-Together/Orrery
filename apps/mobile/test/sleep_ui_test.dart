import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/sleep/sleep_digest.dart';
import 'package:orrery_remote/sleep/sleep_providers.dart';
import 'package:orrery_remote/sleep/sleep_rules.dart';
import 'package:orrery_remote/sleep/sleep_tile.dart';

class _Scheduler implements DigestScheduler {
  @override
  Future<void> schedule(DateTime at, String t, String b, String p) async {}

  @override
  Future<void> cancel() async {}
}

void main() {
  testWidgets('switches and exceptions persist', (tester) async {
    final kv = MemorySecureKv();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          sleepKvProvider.overrideWithValue(kv),
          sleepSchedulerProvider.overrideWithValue(_Scheduler()),
        ],
        child: MaterialApp(
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          locale: const Locale('vi'),
          home: const Scaffold(body: SingleChildScrollView(child: SleepTile())),
        ),
      ),
    );
    await tester.pump();
    expect(find.text('Chế độ đi ngủ'), findsOneWidget);
    expect(find.byKey(const ValueKey('sleep-start')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('sleep-switch')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('sleep-start')), findsOneWidget);
    expect(find.text('23:00'), findsOneWidget);
    expect(find.text('07:00'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('sleep-keep-waiting')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sleep-keep-error')));
    await tester.pumpAndSettle();
    final saved = SleepConfig.decode(await kv.read(sleepConfigKey));
    expect(saved.enabled, isTrue);
    expect(saved.keepWaiting, isTrue);
    expect(saved.keepError, isTrue);
    final box = tester.getSize(find.byKey(const ValueKey('sleep-start')));
    expect(box.height, greaterThanOrEqualTo(44));
  });
}
