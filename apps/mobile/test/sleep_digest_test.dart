import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/push/local_notifier.dart';
import 'package:orrery_remote/push/push_background.dart';
import 'package:orrery_remote/push/push_notice.dart';
import 'package:orrery_remote/push/waiting_record.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/sleep/sleep_digest.dart';
import 'package:orrery_remote/sleep/sleep_rules.dart';

class FakeScheduler implements DigestScheduler {
  final List<({DateTime at, String title, String body, String payload})> set =
      [];
  int cancels = 0;

  @override
  Future<void> schedule(DateTime at, String t, String b, String p) async =>
      set.add((at: at, title: t, body: b, payload: p));

  @override
  Future<void> cancel() async => cancels++;
}

class FakeNotifier implements PushNotifier {
  final List<PushNotice> shown = [];

  @override
  Future<bool> init({void Function(String? payload)? onTap}) async => true;

  @override
  Future<void> show(PushNotice notice, {required String channelName}) async =>
      shown.add(notice);

  @override
  Future<void> clearMachine(String machine) async {}

  @override
  Future<String?> launchPayload() async => null;
}

DateTime utc(int d, int h, int m) => DateTime.utc(2026, 12, d, h, m);

void main() {
  late MemorySecureKv kv;
  late FakeScheduler sched;
  late DateTime now;
  Duration offset = Duration.zero;

  SleepDigest digest() => SleepDigest(
    kv: kv,
    scheduler: sched,
    localeCode: () => 'vi',
    now: () => now,
    offset: offset,
  );

  setUp(() {
    kv = MemorySecureKv();
    sched = FakeScheduler();
    now = utc(14, 23, 30);
    offset = Duration.zero;
  });

  Future<void> enable([SleepConfig? c]) =>
      writeSleepConfig(kv, c ?? const SleepConfig(enabled: true));

  test(
    'builds the morning text from done, error and waiting records',
    () async {
      await enable();
      final d = digest();
      for (var i = 0; i < 4; i++) {
        await d.note('done');
      }
      await d.note('error');
      now = utc(15, 2, 0);
      await recordPushedWaiting(kv, {'m': 'm1', 'w': '2'}, now);
      await d.note('permission');
      final last = sched.set.last;
      expect(last.body, 'Đêm qua: 4 xong, 1 lỗi, 2 chờ bạn');
      expect(last.title, 'Bản tin sáng');
      expect(last.at, utc(15, 7, 0));
      expect(last.payload, '{"k":"sleep"}');
    },
  );

  test('empty night schedules nothing', () async {
    await enable();
    await digest().note('running');
    await digest().refresh();
    expect(sched.set, isEmpty);
  });

  test('omits zero parts', () async {
    await enable();
    await digest().note('error');
    expect(sched.set.last.body, 'Đêm qua: 1 lỗi');
  });

  test('disabled records nothing', () async {
    await digest().note('done');
    expect(sched.set, isEmpty);
    expect(await kv.read(sleepTallyKey), isNull);
  });

  test('sends once per night, then the next night starts fresh', () async {
    await enable();
    final d = digest();
    await d.note('done');
    expect(sched.set, hasLength(1));
    now = utc(15, 7, 1);
    await d.note('done');
    expect(sched.set, hasLength(1));
    expect(await kv.read(sleepSentKey), '2026-12-15');
    expect(await kv.read(sleepTallyKey), isNull);
    await d.refresh();
    expect(sched.set, hasLength(1));
    now = utc(15, 23, 40);
    await d.note('done');
    expect(sched.set, hasLength(2));
    expect(sched.set.last.at, utc(16, 7, 0));
    expect(sched.set.last.body, 'Đêm qua: 1 xong');
  });

  test('later push of the same night replaces the schedule text', () async {
    await enable();
    final d = digest();
    await d.note('done');
    await d.note('done');
    expect(sched.set.map((e) => e.body), [
      'Đêm qua: 1 xong',
      'Đêm qua: 2 xong',
    ]);
    expect(sched.set.map((e) => e.at).toSet(), {utc(15, 7, 0)});
  });

  test('timezone change moves the end of the night', () async {
    await enable();
    now = utc(14, 17, 0);
    offset = const Duration(hours: 7);
    await digest().note('done');
    expect(sched.set.last.at, utc(15, 0, 0));
    sched.set.clear();
    await kv.delete(sleepTallyKey);
    offset = const Duration(hours: -5);
    await digest().note('done');
    expect(sched.set, isEmpty);
  });

  test('turning off clears the pending digest', () async {
    await enable();
    await digest().note('done');
    await digest().clear();
    expect(sched.cancels, 1);
    expect(await kv.read(sleepTallyKey), isNull);
  });

  group('background push', () {
    final data = {'m': 'm1', 'k': 'done', 'p': 'p1'};

    Future<FakeNotifier> run(
      Map<String, String> d,
      DateTime at, {
      SleepConfig? config,
      FakeScheduler? scheduler,
    }) async {
      await writeSleepConfig(kv, config ?? const SleepConfig(enabled: true));
      final n = FakeNotifier();
      await handleBackgroundPush(
        PushArrival(d, shown: false),
        kv: kv,
        machineKey: (_) async => null,
        notifier: n,
        languageCode: 'vi',
        digest: scheduler,
        now: at,
      );
      return n;
    }

    test('shows quietly in sleep and still records', () async {
      final at = DateTime(2026, 12, 14, 23, 30);
      final n = await run(data, at, scheduler: sched);
      expect(n.shown.single.quiet, isTrue);
      expect(NightTally.decode(await kv.read(sleepTallyKey))?.done, 1);
      expect(sched.set.single.body, 'Đêm qua: 1 xong');
    });

    test('loud outside sleep', () async {
      final n = await run(data, DateTime(2026, 12, 14, 12, 0));
      expect(n.shown.single.quiet, isFalse);
    });

    test('permission exception stays loud, error stays quiet', () async {
      const c = SleepConfig(enabled: true, keepWaiting: true);
      final at = DateTime(2026, 12, 15, 2, 0);
      final p = await run({...data, 'k': 'permission'}, at, config: c);
      expect(p.shown.single.quiet, isFalse);
      final e = await run({...data, 'k': 'error'}, at, config: c);
      expect(e.shown.single.quiet, isTrue);
    });

    test('waiting counts feed the digest', () async {
      final at = DateTime(2026, 12, 15, 2, 0);
      await run({'m': 'm1', 'k': 'question', 'w': '3'}, at, scheduler: sched);
      expect(sched.set.last.body, 'Đêm qua: 3 chờ bạn');
      expect((await readPushedWaiting(kv, now: at))['m1']?.count, 3);
    });
  });
}
