import 'dart:convert';

import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/pane_link.dart';
import 'package:orrery_remote/push/local_notifier.dart';
import 'package:orrery_remote/push/push_background.dart';
import 'package:orrery_remote/push/push_notice.dart';
import 'package:orrery_remote/push/push_service.dart';
import 'package:orrery_remote/remote/secure_kv.dart';

import 'push_present_test.dart' show FakeNotifier;

PushNotice alert(String kind, {String? pane}) =>
    fixedPushNotice({'m': 'm1', 'k': kind, 'p': ?pane}, pushStrings('en'));

void main() {
  test('clash and crash are push kinds', () {
    expect(pushKind('clash'), 'clash');
    expect(pushKind('crash'), 'crash');
    expect(pushKind('bogus'), 'attention');
    expect(isForcedKind('clash'), isTrue);
    expect(isForcedKind('crash'), isTrue);
    expect(isForcedKind('open'), isTrue);
    expect(isForcedKind('done'), isFalse);
  });

  test('fixed text in both languages', () {
    final en = pushStrings('en');
    final vi = pushStrings('vi');
    expect(fixedPushText(en, 'clash').$1, 'Files touched across projects');
    expect(
      fixedPushText(en, 'clash').$2,
      'Two projects edited the same file. Open Orrery on the computer.',
    );
    expect(fixedPushText(en, 'crash').$1, 'App crashed on a test device');
    expect(fixedPushText(en, 'crash').$2, 'Open Orrery to see the crash.');
    expect(fixedPushText(vi, 'clash').$1, 'Đụng file xuyên project');
    expect(fixedPushText(vi, 'crash').$1, 'App bị crash trên máy test');
  });

  test('tag is machine and kind, never the pane', () {
    expect(alert('clash', pane: 'p1').tag, 'm1:clash');
    expect(alert('clash').tag, 'm1:clash');
    expect(alert('crash').tag, 'm1:crash');
    expect(alert('done', pane: 'p1').tag, 'm1:p1');
  });

  test('payload carries kind and pane for alerts', () {
    final data = pushTapData(alert('clash', pane: 'p1').payload)!;
    expect(data, {'m': 'm1', 'p': 'p1', 'k': 'clash'});
    expect(pushTapData(alert('done', pane: 'p1').payload), {
      'm': 'm1',
      'p': 'p1',
    });
  });

  test('alerts use the alerts channel with a big text style', () {
    final d = noticeDetails(
      alert('crash').withQuiet(false),
      channelName: 'x',
      openLabel: 'Open',
      alertsChannelName: 'Alerts',
    );
    expect(d.channelId, alertsChannel);
    expect(d.channelName, 'Alerts');
    expect(d.importance, Importance.high);
    expect(d.styleInformation, isA<BigTextStyleInformation>());
    expect(d.tag, 'm1:crash');
    final other = noticeDetails(
      alert('done'),
      channelName: 'x',
      openLabel: 'Open',
    );
    expect(other.channelId, attentionChannel);
  });

  test('quiet hours push alerts to the quiet channel', () {
    final d = noticeDetails(
      alert('clash').withQuiet(true),
      channelName: 'x',
      openLabel: 'Open',
      quietChannelName: 'Quiet',
    );
    expect(d.channelId, quietChannel);
  });

  test('tap target: clash with pane opens it, without pane opens machine', () {
    expect(
      pushLink({'m': 'm1', 'k': 'clash', 'p': 'p1'}).toString(),
      'orrery-remote://m/m1/p/p1',
    );
    expect(
      pushLink({'m': 'm1', 'k': 'clash'}).toString(),
      'orrery-remote://m/m1',
    );
  });

  test('tap target: crash opens test devices of that machine', () {
    final uri = pushLink({'m': 'm1', 'k': 'crash'})!;
    expect(uri.toString(), 'orrery-remote://m/m1/testdev');
    final link = parsePaneLink(uri)!;
    expect(link.machineId, 'm1');
    expect(link.paneKey, isNull);
    expect(link.testDev, isTrue);
    expect(opensTestDev(link, true), isTrue);
    expect(opensTestDev(link, false), isFalse);
    expect(
      opensTestDev(parsePaneLink(Uri.parse('orrery-remote://m/m1'))!, true),
      isFalse,
    );
    expect(pushLink({'m': 'bad id', 'k': 'crash'}), isNull);
  });

  test(
    'background push shows alerts even when paused and replaces by tag',
    () async {
      final kv = MemorySecureKv();
      await kv.write(
        'push.pausedUntil',
        '${DateTime(2999).millisecondsSinceEpoch}',
      );
      final n = FakeNotifier();
      await handleBackgroundPush(
        PushArrival({'m': 'm1', 'k': 'crash'}, shown: false),
        kv: kv,
        machineKey: (_) async => null,
        notifier: n,
        languageCode: 'en',
      );
      expect(n.shown.single.kind, 'crash');
      expect(n.shown.single.tag, 'm1:crash');
      expect(jsonDecode(n.shown.single.payload!)['k'], 'crash');
    },
  );
}
