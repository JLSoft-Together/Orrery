import 'package:clock/clock.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/theme/orrery_theme.dart';
import 'package:orrery_remote/update/update_banner.dart';
import 'package:orrery_remote/update/update_controller.dart';
import 'package:orrery_remote/update/update_feed.dart';
import 'package:orrery_remote/update/update_rules.dart';
import 'package:orrery_remote/update/update_tile.dart';

class FakeFeed implements ReleaseFeed {
  FakeFeed(this.result);

  FeedResult result;
  int calls = 0;

  @override
  Future<FeedResult> latest() async {
    calls++;
    return result;
  }
}

ReleaseInfo info(String v, {bool apk = true, bool digest = true}) =>
    ReleaseInfo(
      version: v,
      notes: 'Sửa lỗi',
      page: Uri.parse(updatePageUrl),
      apk: apk
          ? ReleaseApk(
              name: 'Orrery-Remote-$v.apk',
              size: 100,
              url: Uri.parse('https://github.com/x/y/z.apk'),
              sha256: digest ? 'a' * 64 : null,
            )
          : null,
    );

ProviderContainer make(
  FakeFeed feed,
  MemorySecureKv kv, {
  String current = '4.0.11',
  DateTime? updated,
}) {
  final c = ProviderContainer(
    overrides: [
      updateFeedProvider.overrideWithValue(feed),
      updateKvProvider.overrideWithValue(kv),
      appBuildProvider.overrideWithValue(
        Future.value(AppBuild(current, updated)),
      ),
    ],
  );
  addTearDown(c.dispose);
  return c;
}

void main() {
  bannerTests();
  test('launch check finds a newer release and stamps the time', () async {
    final feed = FakeFeed(FeedRelease(info('4.1.0')));
    final kv = MemorySecureKv();
    final c = make(feed, kv);
    await c.read(updateProvider.notifier).checkOnLaunch();
    final s = c.read(updateProvider);
    expect(s.phase, UpdatePhase.available);
    expect(s.release!.version, '4.1.0');
    expect(s.current, '4.0.11');
    expect(kv.data[updateCheckKey('4.0.11')], isNotNull);
  });

  test('launch check is skipped inside 12 hours, runs after', () async {
    final feed = FakeFeed(FeedRelease(info('4.1.0')));
    final kv = MemorySecureKv();
    final now = DateTime(2026, 12, 15, 12);
    kv.data[updateCheckKey('4.0.11')] =
        '${now.subtract(const Duration(hours: 3)).millisecondsSinceEpoch}';
    await withClock(Clock.fixed(now), () async {
      final c = make(feed, kv);
      await c.read(updateProvider.notifier).checkOnLaunch();
      expect(feed.calls, 0);
      expect(c.read(updateProvider).current, '4.0.11');
      kv.data[updateCheckKey('4.0.11')] =
          '${now.subtract(const Duration(hours: 13)).millisecondsSinceEpoch}';
      final c2 = make(feed, kv);
      await c2.read(updateProvider.notifier).checkOnLaunch();
      expect(feed.calls, 1);
    });
  });

  test('a new version key checks again', () async {
    final feed = FakeFeed(FeedRelease(null));
    final kv = MemorySecureKv();
    kv.data[updateCheckKey('4.0.11')] =
        '${DateTime.now().millisecondsSinceEpoch}';
    final c = make(feed, kv, current: '4.1.0');
    await c.read(updateProvider.notifier).checkOnLaunch();
    expect(feed.calls, 1);
  });

  test('same or older release is up to date', () async {
    final c = make(FakeFeed(FeedRelease(info('4.0.11'))), MemorySecureKv());
    await c.read(updateProvider.notifier).checkNow();
    expect(c.read(updateProvider).phase, UpdatePhase.upToDate);
    expect(c.read(updateProvider).release, isNull);
  });

  test('network failure is quiet on launch and loud on demand', () async {
    final feed = FakeFeed(const FeedFailure(offline: true));
    final kv = MemorySecureKv();
    final c = make(feed, kv);
    await c.read(updateProvider.notifier).checkOnLaunch();
    expect(c.read(updateProvider).phase, UpdatePhase.idle);
    expect(kv.data, isEmpty);
    await c.read(updateProvider.notifier).checkNow();
    expect(c.read(updateProvider).phase, UpdatePhase.offline);
    feed.result = const FeedFailure(offline: false);
    await c.read(updateProvider.notifier).checkNow();
    expect(c.read(updateProvider).phase, UpdatePhase.failed);
    feed.result = FeedRelease(info('9.0.0'));
    await c.read(updateProvider.notifier).checkNow();
    expect(c.read(updateProvider).phase, UpdatePhase.available);
  });

  test('found release is remembered and shown without network', () async {
    final kv = MemorySecureKv();
    final c1 = make(FakeFeed(FeedRelease(info('4.1.0'))), kv);
    await c1.read(updateProvider.notifier).checkOnLaunch();
    expect(kv.data[updateFoundKey], isNotNull);
    final feed2 = FakeFeed(const FeedFailure(offline: true));
    final c2 = make(feed2, kv);
    await c2.read(updateProvider.notifier).checkOnLaunch();
    expect(feed2.calls, 0);
    expect(c2.read(updateProvider).hasUpdate, isTrue);
    expect(c2.read(updateProvider).release!.version, '4.1.0');
    expect(c2.read(updateProvider).release!.apk!.installable, isTrue);
  });

  test('found release is dropped once the app is that version', () async {
    final kv = MemorySecureKv();
    final c1 = make(FakeFeed(FeedRelease(info('4.1.0'))), kv);
    await c1.read(updateProvider.notifier).checkOnLaunch();
    final c2 = make(FakeFeed(FeedRelease(info('4.1.0'))), kv, current: '4.1.0');
    await c2.read(updateProvider.notifier).checkOnLaunch();
    expect(c2.read(updateProvider).hasUpdate, isFalse);
    expect(kv.data.containsKey(updateFoundKey), isFalse);
  });

  test(
    'install loop: same versionName after install stops the prompt',
    () async {
      final kv = MemorySecureKv();
      final feed = FakeFeed(FeedRelease(info('4.1.1')));
      final c1 = make(feed, kv);
      final n1 = c1.read(updateProvider.notifier);
      await n1.checkOnLaunch();
      expect(c1.read(updateProvider).hasUpdate, isTrue);
      await n1.markInstalling(c1.read(updateProvider).release!);
      expect(kv.data[updatePendingKey], isNotNull);
      final later = DateTime.now().add(const Duration(minutes: 5));
      final c2 = make(feed, kv, updated: later);
      await c2.read(updateProvider.notifier).checkNow();
      final s = c2.read(updateProvider);
      expect(s.current, '4.0.11');
      expect(s.effective, '4.1.1');
      expect(s.hasUpdate, isFalse);
      expect(s.phase, UpdatePhase.upToDate);
      expect(kv.data.containsKey(updatePendingKey), isFalse);
      expect(kv.data[updateInstalledKey], isNotNull);
    },
  );

  test('cancelled installer leaves the update offered', () async {
    final kv = MemorySecureKv();
    final feed = FakeFeed(FeedRelease(info('4.1.1')));
    final c1 = make(feed, kv);
    final n1 = c1.read(updateProvider.notifier);
    await n1.checkOnLaunch();
    await n1.markInstalling(c1.read(updateProvider).release!);
    final c2 = make(
      feed,
      kv,
      updated: DateTime.now().subtract(const Duration(days: 30)),
    );
    await c2.read(updateProvider.notifier).checkNow();
    expect(c2.read(updateProvider).hasUpdate, isTrue);
  });

  test('banner can be dismissed per version', () async {
    final kv = MemorySecureKv();
    final c = make(FakeFeed(FeedRelease(info('4.1.0'))), kv);
    final n = c.read(updateProvider.notifier);
    await n.checkOnLaunch();
    expect(c.read(updateProvider).showBanner, isTrue);
    await n.dismiss();
    expect(c.read(updateProvider).showBanner, isFalse);
    expect(c.read(updateProvider).hasUpdate, isTrue);
    final c2 = make(FakeFeed(FeedRelease(info('4.1.0'))), kv);
    await c2.read(updateProvider.notifier).checkOnLaunch();
    expect(c2.read(updateProvider).showBanner, isFalse);
    final c3 = make(FakeFeed(FeedRelease(info('4.2.0'))), kv)
      ..read(updateProvider);
    await c3.read(updateProvider.notifier).checkNow();
    expect(c3.read(updateProvider).showBanner, isTrue);
  });

  Future<void> pump(WidgetTester t, ProviderContainer c) => t.pumpWidget(
    UncontrolledProviderScope(
      container: c,
      child: MaterialApp(
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        locale: const Locale('vi'),
        theme: buildOrreryTheme(RemoteTheme.fallback, Brightness.light),
        home: const Scaffold(body: SingleChildScrollView(child: UpdateTile())),
      ),
    ),
  );

  testWidgets('tile shows the new version, notes and install button', (
    t,
  ) async {
    final c = make(FakeFeed(FeedRelease(info('4.1.0'))), MemorySecureKv());
    await pump(t, c);
    await t.tap(find.byKey(const ValueKey('upd-check')));
    await t.pumpAndSettle();
    expect(find.text('Có bản 4.1.0'), findsOneWidget);
    expect(find.text('Phiên bản 4.0.11'), findsOneWidget);
    expect(find.text('Sửa lỗi'), findsOneWidget);
    expect(find.byKey(const ValueKey('upd-install')), findsOneWidget);
  });

  testWidgets('tile says up to date and retries after an error', (t) async {
    final feed = FakeFeed(const FeedFailure(offline: true));
    final c = make(feed, MemorySecureKv());
    await pump(t, c);
    await t.tap(find.byKey(const ValueKey('upd-check')));
    await t.pumpAndSettle();
    expect(find.text('Không có mạng. Thử lại.'), findsOneWidget);
    feed.result = FeedRelease(info('4.0.11'));
    await t.tap(find.byKey(const ValueKey('upd-check')));
    await t.pumpAndSettle();
    expect(find.text('Bạn đang dùng bản mới nhất.'), findsOneWidget);
  });

  testWidgets('release without checksum or apk offers no install', (t) async {
    final feed = FakeFeed(FeedRelease(info('4.1.0', digest: false)));
    final c = make(feed, MemorySecureKv());
    await pump(t, c);
    await t.tap(find.byKey(const ValueKey('upd-check')));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('upd-install')), findsNothing);
    expect(find.textContaining('mã kiểm tra'), findsOneWidget);
    feed.result = FeedRelease(info('4.2.0', apk: false));
    await t.tap(find.byKey(const ValueKey('upd-check')));
    await t.pumpAndSettle();
    expect(find.text('Bản này chưa có file Android.'), findsOneWidget);
  });
}

void bannerTests() {
  Future<void> pump(WidgetTester t, ProviderContainer c) => t.pumpWidget(
    UncontrolledProviderScope(
      container: c,
      child: MaterialApp(
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        locale: const Locale('vi'),
        theme: buildOrreryTheme(RemoteTheme.fallback, Brightness.light),
        home: const Scaffold(body: Column(children: [UpdateBanner()])),
      ),
    ),
  );

  testWidgets('banner shows the version, opens the page, closes', (t) async {
    final c = make(FakeFeed(FeedRelease(info('4.1.0'))), MemorySecureKv());
    await t.runAsync(() => c.read(updateProvider.notifier).checkOnLaunch());
    await pump(t, c);
    expect(find.text('Có bản 4.1.0'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('upd-banner')));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('upd-check')), findsOneWidget);
    Navigator.of(t.element(find.byKey(const ValueKey('upd-check')))).pop();
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('upd-banner-close')));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('upd-banner')), findsNothing);
  });
}
