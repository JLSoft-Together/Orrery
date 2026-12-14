import 'package:clock/clock.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/remote/link_state.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/push/push_notice.dart';
import 'package:orrery_remote/ui/link_message.dart';
import 'package:orrery_remote/ui/offline_text.dart';
import 'package:orrery_remote/ui/workspace/offline_notice.dart';

void main() {
  final en = lookupAppLocalizations(const Locale('en'));
  final vi = lookupAppLocalizations(const Locale('vi'));
  const offline = RemoteCommandException('offline');
  const ready = LinkState(status: LinkStatus.ready, route: LinkRoute.relay);

  group('connFailure', () {
    test('ready link with offline code means the desktop is silent', () {
      expect(
        connFailure(ready, offline),
        const ConnFailure(ConnFailureKind.peerSilent),
      );
    });

    test('network lost reason means the phone is offline', () {
      const link = LinkState(
        status: LinkStatus.reconnecting,
        reason: LinkReason.networkLost,
      );
      expect(
        connFailure(link, offline),
        const ConnFailure(ConnFailureKind.phoneOffline),
      );
    });

    test('other reasons keep the reason', () {
      for (final reason in [
        LinkReason.desktopAbsent,
        LinkReason.remoteOff,
        LinkReason.restarting,
        LinkReason.tokenExpired,
        LinkReason.rateLimited,
        LinkReason.handshakeFailed,
        LinkReason.noRoute,
      ]) {
        final link = LinkState(status: LinkStatus.offline, reason: reason);
        expect(
          connFailure(link, offline),
          ConnFailure(ConnFailureKind.linkDown, reason),
        );
      }
    });

    test('no reason falls to unreachable', () {
      expect(
        connFailure(const LinkState(status: LinkStatus.offline), offline),
        const ConnFailure(ConnFailureKind.unreachable),
      );
    });

    test('other codes and errors are not connection failures', () {
      expect(connFailure(ready, const RemoteCommandException('busy')), isNull);
      expect(connFailure(ready, StateError('x')), isNull);
    });
  });

  group('connFailureText', () {
    test('names the machine in every tier, en and vi', () {
      const link = LinkState(
        status: LinkStatus.offline,
        reason: LinkReason.remoteOff,
      );
      final cases = [
        connFailure(ready, offline),
        connFailure(link, offline),
        connFailure(
          const LinkState(
            status: LinkStatus.offline,
            reason: LinkReason.networkLost,
          ),
          offline,
        ),
        connFailure(const LinkState(status: LinkStatus.offline), offline),
      ];
      for (final l in [en, vi]) {
        for (final f in cases) {
          expect(connFailureText(l, 'May 2', f), contains('May 2'));
        }
      }
    });

    test('silent tier tells the owner to open the desktop window', () {
      final text = connFailureText(
        vi,
        'May 2',
        const ConnFailure(ConnFailureKind.peerSilent),
      );
      expect(text, contains('không phản hồi lệnh'));
      expect(text, contains('Orrery'));
    });

    test('null failure gives null', () {
      expect(connFailureText(en, 'x', null), isNull);
    });
  });

  group('retryRemaining', () {
    test('counts down and stops at zero', () {
      const total = Duration(seconds: 10);
      expect(retryRemaining(null, Duration.zero), isNull);
      expect(
        retryRemaining(total, const Duration(seconds: 4)),
        const Duration(seconds: 6),
      );
      expect(retryRemaining(total, total), isNull);
      expect(retryRemaining(total, const Duration(seconds: 30)), isNull);
    });
  });

  group('offlineDetail', () {
    final now = DateTime(2026, 12, 14, 12, 0);

    test('joins reason, countdown and data age', () {
      final text = offlineDetail(
        en,
        link: LinkState(
          status: LinkStatus.reconnecting,
          reason: LinkReason.desktopAbsent,
          attempt: 3,
          retryIn: const Duration(seconds: 10),
          retrySetAt: now.subtract(const Duration(seconds: 4)),
        ),
        updatedAt: now.subtract(const Duration(minutes: 14)),
        now: now,
      );
      final lines = text.split('\n');
      expect(lines.length, 3);
      expect(lines[1], 'Reconnecting in 6s, attempt 3');
      expect(lines[2], 'Data is 14m old');
    });

    test('drops missing parts', () {
      final text = offlineDetail(
        vi,
        link: const LinkState(status: LinkStatus.offline),
        updatedAt: null,
        now: now,
      );
      expect(text, isEmpty);
    });

    test('shows reconnecting once the countdown has run out', () {
      final link = LinkState(
        status: LinkStatus.reconnecting,
        retryIn: const Duration(seconds: 5),
        retrySetAt: now.subtract(const Duration(seconds: 9)),
      );
      expect(
        offlineDetail(en, link: link, updatedAt: null, now: now),
        'Reconnecting...',
      );
      expect(
        offlineDetail(vi, link: link, updatedAt: null, now: now),
        'Đang nối lại...',
      );
    });

    test('countdown starts at retrySetAt, not at widget build', () {
      final text = offlineDetail(
        en,
        link: LinkState(
          status: LinkStatus.reconnecting,
          attempt: 1,
          retryIn: const Duration(seconds: 10),
          retrySetAt: now.subtract(const Duration(seconds: 7)),
        ),
        updatedAt: null,
        now: now,
      );
      expect(text, 'Reconnecting in 3s, attempt 1');
    });
  });

  test('pushTitleWithMachine prefixes only when a label exists', () {
    expect(pushTitleWithMachine(en, 'Done', null), 'Done');
    expect(pushTitleWithMachine(en, 'Done', ''), 'Done');
    expect(pushTitleWithMachine(en, 'Done', 'Mac mini'), 'Mac mini: Done');
  });

  testWidgets('OfflineNotice counts down with its own timer', (tester) async {
    var now = DateTime(2026, 12, 14, 12, 0);
    final fixed = Clock(() => now);
    await withClock(fixed, () async {
      await tester.pumpWidget(
        MaterialApp(
          locale: const Locale('en'),
          localizationsDelegates: const [
            AppLocalizations.delegate,
            GlobalMaterialLocalizations.delegate,
            GlobalWidgetsLocalizations.delegate,
          ],
          supportedLocales: AppLocalizations.supportedLocales,
          home: Scaffold(
            body: OfflineNotice(
              link: LinkState(
                status: LinkStatus.reconnecting,
                attempt: 2,
                retryIn: const Duration(seconds: 5),
                retrySetAt: now,
              ),
              updatedAt: null,
              onRetry: () {},
            ),
          ),
        ),
      );
      expect(find.textContaining('attempt 2'), findsOneWidget);
      expect(find.textContaining('in 5s'), findsOneWidget);
      now = now.add(const Duration(seconds: 2));
      await tester.pump(const Duration(seconds: 1));
      await tester.pump(const Duration(seconds: 1));
      expect(find.textContaining('in 3s'), findsOneWidget);
      await tester.pumpWidget(const SizedBox());
    });
  });
}
