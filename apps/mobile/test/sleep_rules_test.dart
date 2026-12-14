import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/sleep/sleep_rules.dart';

const on = SleepConfig(enabled: true);
const hcm = Duration(hours: 7);
const nyc = Duration(hours: -5);

DateTime at(int d, int h, int m) => DateTime.utc(2026, 12, d, h, m);

void main() {
  group('inSleep', () {
    test('off when disabled or empty window', () {
      expect(
        inSleep(const SleepConfig(), at(14, 23, 30), offset: Duration.zero),
        isFalse,
      );
      expect(
        inSleep(
          const SleepConfig(enabled: true, startMin: 60, endMin: 60),
          at(14, 1, 0),
          offset: Duration.zero,
        ),
        isFalse,
      );
    });

    test('crosses midnight', () {
      bool s(int d, int h, int m) =>
          inSleep(on, at(d, h, m), offset: Duration.zero);
      expect(s(14, 22, 59), isFalse);
      expect(s(14, 23, 0), isTrue);
      expect(s(14, 23, 59), isTrue);
      expect(s(15, 0, 0), isTrue);
      expect(s(15, 6, 59), isTrue);
      expect(s(15, 7, 0), isFalse);
      expect(s(15, 12, 0), isFalse);
    });

    test('same-day window', () {
      const day = SleepConfig(
        enabled: true,
        startMin: 13 * 60,
        endMin: 15 * 60,
      );
      expect(inSleep(day, at(14, 12, 59), offset: Duration.zero), isFalse);
      expect(inSleep(day, at(14, 13, 0), offset: Duration.zero), isTrue);
      expect(inSleep(day, at(14, 14, 59), offset: Duration.zero), isTrue);
      expect(inSleep(day, at(14, 15, 0), offset: Duration.zero), isFalse);
    });

    test('same instant, different timezone', () {
      final instant = at(14, 17, 0);
      expect(inSleep(on, instant, offset: hcm), isTrue);
      expect(inSleep(on, instant, offset: nyc), isFalse);
      expect(inSleep(on, instant, offset: Duration.zero), isFalse);
    });
  });

  group('nightEnd', () {
    test('before midnight ends next morning', () {
      expect(nightEnd(on, at(14, 23, 30), offset: Duration.zero), at(15, 7, 0));
    });

    test('after midnight ends same morning', () {
      expect(nightEnd(on, at(15, 2, 0), offset: Duration.zero), at(15, 7, 0));
    });

    test('follows the phone offset', () {
      expect(nightEnd(on, at(14, 17, 0), offset: hcm), at(15, 0, 0));
      expect(nightEnd(on, at(15, 4, 0), offset: nyc), at(15, 12, 0));
    });

    test('night key is the wall date of the end', () {
      expect(nightKey(at(15, 7, 0), offset: Duration.zero), '2026-12-15');
      expect(nightKey(at(14, 18, 0), offset: hcm), '2026-12-15');
    });
  });

  group('pushVolume', () {
    PushVolume v(SleepConfig c, String kind, {DateTime? when}) =>
        pushVolume(c, kind, when ?? at(15, 2, 0), offset: Duration.zero);

    test('loud outside sleep', () {
      expect(v(on, 'done', when: at(15, 12, 0)), PushVolume.loud);
    });

    test('quiet inside sleep', () {
      for (final k in [
        'done',
        'error',
        'permission',
        'question',
        'attention',
      ]) {
        expect(v(on, k), PushVolume.quiet, reason: k);
      }
    });

    test('exceptions stay loud', () {
      const w = SleepConfig(enabled: true, keepWaiting: true);
      expect(v(w, 'permission'), PushVolume.loud);
      expect(v(w, 'question'), PushVolume.loud);
      expect(v(w, 'error'), PushVolume.quiet);
      const x = SleepConfig(enabled: true, keepError: true);
      expect(v(x, 'error'), PushVolume.loud);
      expect(v(x, 'permission'), PushVolume.quiet);
    });

    test('security, open, apk, test are never silenced', () {
      for (final k in ['security', 'open', 'apk', 'test']) {
        expect(v(on, k), PushVolume.loud, reason: k);
      }
    });

    test('disabled never silences', () {
      expect(v(const SleepConfig(), 'done'), PushVolume.loud);
    });
  });

  group('config json', () {
    test('round trip and defaults', () {
      const c = SleepConfig(
        enabled: true,
        startMin: 22 * 60 + 30,
        endMin: 6 * 60,
        keepWaiting: true,
      );
      expect(SleepConfig.decode(c.encode()), c);
      expect(SleepConfig.decode(null), const SleepConfig());
      expect(SleepConfig.decode('{bad'), const SleepConfig());
      expect(const SleepConfig().startMin, 23 * 60);
      expect(const SleepConfig().endMin, 7 * 60);
      expect(
        SleepConfig.decode('{"on":true,"s":-4,"e":99999}').startMin,
        sleepDefaultStart,
      );
    });
  });

  group('summarizeNight', () {
    test('counts waiting only inside the window', () {
      final end = at(15, 7, 0);
      final s = summarizeNight(
        config: on,
        end: end,
        tally: NightTally(key: '2026-12-15', end: end, done: 4, error: 1),
        waiting: {
          'a': (count: 2, at: at(15, 1, 0)),
          'b': (count: 5, at: at(14, 20, 0)),
          'c': (count: 3, at: at(15, 7, 30)),
        },
      );
      expect(s, const NightSummary(done: 4, error: 1, waiting: 2));
    });

    test('tally of another night is ignored', () {
      final s = summarizeNight(
        config: on,
        end: at(15, 7, 0),
        tally: NightTally(key: '2026-12-14', end: at(14, 7, 0), done: 9),
        waiting: const {},
      );
      expect(s.isEmpty, isTrue);
    });
  });
}
