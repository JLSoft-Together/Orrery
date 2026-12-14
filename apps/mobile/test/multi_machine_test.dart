import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/home_groups.dart';
import 'package:orrery_remote/app/machine_labels.dart';
import 'package:orrery_remote/remote/link_state.dart';
import 'package:orrery_remote/remote/live_set.dart';
import 'package:orrery_remote/push/waiting_record.dart';
import 'package:orrery_remote/remote/machines.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/model/all_inbox.dart';
import 'package:orrery_remote/ui/model/machine_switch_model.dart';
import 'package:orrery_remote/ui/model/workspace_model.dart';
import 'package:orrery_remote/ui/monitor/view_prefs.dart';

import 'support/ui_fakes.dart';

Uint8List key(int seed) => Uint8List.fromList(List.filled(32, seed));

Machine mk(
  String id,
  String name,
  int seed, {
  int at = 100,
  bool revoked = false,
  String? alias,
}) => Machine(
  id: id,
  name: name,
  mkey: key(seed),
  pairedAt: at,
  revoked: revoked,
  alias: alias,
);

WorkspaceModel model(List<Map<String, dynamic>> panes, {bool inbox = false}) =>
    WorkspaceModel.parse({
      ...workspace([tab('t1', panes, project: '/w/proj')]),
      'inbox': inbox,
    });

Map<String, dynamic> asked(String key, {String sig = 's1', String? since}) => {
  ...pane(key, rail: 'asked', attention: 'waiting'),
  'menu': {
    'sig': sig,
    'kind': 'permission',
    'question': 'Allow edit of $key?',
    'items': [
      {'index': 1, 'label': 'Yes'},
      {'index': 2, 'label': 'No'},
    ],
  },
  'inbox': {'reason': 'permission', 'since': ?since},
};

Map<String, dynamic> flagged(Map<String, dynamic> pane, String reason) => {
  ...pane,
  'inbox': {'reason': reason},
};

void main() {
  group('machine identity', () {
    test('same name but different key stays as two machines', () {
      final g = groupMachines([mk('a', 'PC', 1), mk('b', 'PC', 2)], {});
      expect(g.primary.map((m) => m.id), ['a', 'b']);
      expect(g.duplicates, isEmpty);
    });

    test('same key merges, ready then alive then newest wins', () {
      final a = mk('a', 'PC', 1, at: 100, revoked: true);
      final b = mk('b', 'Other', 1, at: 50);
      final c = mk('c', 'PC', 1, at: 200);
      expect(groupMachines([a, b, c], {}).primary.map((m) => m.id), ['c']);
      expect(groupMachines([a, b, c], {'b'}).primary.map((m) => m.id), ['b']);
      expect(groupMachines([a, b, c], {}).duplicates.map((m) => m.id), [
        'a',
        'b',
      ]);
    });

    test('same id merges even with different keys', () {
      final g = groupMachines([mk('a', 'PC', 1), mk('a', 'PC', 2, at: 5)], {});
      expect(g.primary.length, 1);
      expect(g.duplicates.length, 1);
    });

    test('zero keys never merge by key', () {
      final g = groupMachines([mk('a', 'PC', 0), mk('b', 'Mac', 0)], {});
      expect(g.primary.length, 2);
    });
  });

  group('machine labels', () {
    test('unique names stay plain', () {
      expect(machineLabels([mk('a', 'PC', 1), mk('b', 'Mac', 2)]), {
        'a': 'PC',
        'b': 'Mac',
      });
    });

    test('same name uses os when it tells them apart', () {
      final out = machineLabels([
        mk('a', 'PC', 1),
        mk('b', 'PC', 2),
      ], osOf: (id) => id == 'a' ? 'Windows' : 'macOS');
      expect(out, {'a': 'PC (Windows)', 'b': 'PC (macOS)'});
    });

    test('same name falls back to paired date', () {
      final out = machineLabels([
        mk('a', 'PC', 1, at: 1797249600),
        mk('b', 'PC', 2, at: 1789992000),
      ]);
      expect(out['a'], 'PC (14/12/2026)');
      expect(out['b'], 'PC (21/09/2026)');
    });

    test('same os on both falls back to date, alias counts as name', () {
      final out = machineLabels([
        mk('a', 'X', 1, alias: 'Home'),
        mk('b', 'Y', 2, alias: 'Home'),
      ], osOf: (_) => 'Linux');
      expect(out['a'], startsWith('Home ('));
      expect(out['a'], isNot('Home (Linux)'));
    });

    test('osOfHello reads os then platform', () {
      expect(osOfHello({'os': ' Windows 11 '}), 'Windows 11');
      expect(osOfHello({'platform': 'darwin'}), 'darwin');
      expect(osOfHello({'os': 3}), isNull);
      expect(osOfHello(null), isNull);
    });
  });

  group('live set', () {
    final machines = [
      mk('a', 'A', 1),
      mk('b', 'B', 2),
      mk('r', 'R', 3, revoked: true),
    ];

    test('active plus open, minus revoked and unknown', () {
      expect(
        liveMachineIds(machines: machines, active: 'a', open: {'b', 'r', 'zz'}),
        {'a', 'b'},
      );
      expect(
        liveMachineIds(machines: machines, active: null, open: {}),
        isEmpty,
      );
    });

    test('diff connects the new and drops the old', () {
      final d = diffLive({'a'}, {'b'});
      expect(d.connect, {'b'});
      expect(d.disconnect, {'a'});
      expect(diffLive({'a'}, {'a'}).isEmpty, isTrue);
    });
  });

  group('last tabs', () {
    test('remembers per machine and resolves only existing tabs', () {
      var last = const LastTabs();
      last = last.remember('a', 't2').remember('b', 'x');
      final tabs = model([pane('p1')]).tabs;
      expect(last.of('a'), 't2');
      expect(last.resolve('a', tabs), isNull);
      expect(last.remember('a', 't1').resolve('a', tabs)?.key, 't1');
      expect(last.forget('a').of('a'), isNull);
    });

    test('remember of the same tab keeps the same object', () {
      final last = const LastTabs().remember('a', 't1');
      expect(identical(last.remember('a', 't1'), last), isTrue);
    });
  });

  group('switch rows', () {
    SwitchRow row(String id, int waiting, bool current) => SwitchRow(
      id: id,
      label: id,
      link: const LinkState(status: LinkStatus.ready),
      waiting: waiting,
      current: current,
    );

    test('others waiting skips the current machine', () {
      expect(
        othersWaiting([
          row('a', 5, true),
          row('b', 2, false),
          row('c', 1, false),
        ]),
        3,
      );
    });

    test('next machine stops at the ends', () {
      expect(nextMachineId(['a', 'b', 'c'], 'b', 1), 'c');
      expect(nextMachineId(['a', 'b', 'c'], 'b', -1), 'a');
      expect(nextMachineId(['a', 'b', 'c'], 'c', 1), isNull);
      expect(nextMachineId(['a', 'b', 'c'], 'x', 1), isNull);
    });

    test('waitingOf counts asked and failed panes', () {
      final m = model([
        pane('p1', rail: 'asked'),
        pane('p2', rail: 'failed'),
        pane('p3', rail: 'working'),
      ]);
      expect(waitingOf(m), 2);
    });
  });

  group('all inbox', () {
    test('ranks by urgency, then oldest, then machine order', () {
      final a = MachineInbox(
        id: 'a',
        name: 'A',
        live: true,
        model: model([
          flagged(pane('a-fail', rail: 'failed'), 'failed'),
          asked('a-perm', since: '2026-12-14T10:00:00Z'),
        ], inbox: true),
      );
      final b = MachineInbox(
        id: 'b',
        name: 'B',
        live: false,
        model: model([
          asked('b-perm', since: '2026-12-14T09:00:00Z'),
          flagged(pane('b-q', attention: 'waiting'), 'question'),
        ], inbox: true),
      );
      final inbox = mergeInbox([a, b]);
      expect(inbox.rows.map((r) => r.row.pane.key), [
        'b-perm',
        'a-perm',
        'b-q',
        'a-fail',
      ]);
      expect(inbox.waiting, 4);
      expect(inbox.rows.first.machineName, 'B');
    });

    test(
      'done rows only count as items in inbox mode and never as waiting',
      () {
        final plain = MachineInbox(
          id: 'a',
          name: 'A',
          live: true,
          model: model([pane('p', rail: 'done', attention: 'done')]),
        );
        expect(mergeInbox([plain]).isEmpty, isTrue);
        final flagged = MachineInbox(
          id: 'a',
          name: 'A',
          live: true,
          model: model([
            {
              ...pane('p', rail: 'done', attention: 'done'),
              'inbox': {'reason': 'done'},
            },
          ], inbox: true),
        );
        final inbox = mergeInbox([flagged]);
        expect(inbox.rows.length, 1);
        expect(inbox.waiting, 0);
      },
    );

    test('answered rows are hidden so the count drops at once', () {
      final src = MachineInbox(
        id: 'a',
        name: 'A',
        live: true,
        model: model([asked('p1'), asked('p2')]),
      );
      final all = mergeInbox([src]);
      expect(all.waiting, 2);
      final hidden = {all.rows.first.key};
      expect(mergeInbox([src], hidden: hidden).waiting, 1);
    });

    test('a new question on the same pane is a different key', () {
      MachineInbox src(String sig) => MachineInbox(
        id: 'a',
        name: 'A',
        live: true,
        model: model([asked('p1', sig: sig)]),
      );
      final first = mergeInbox([src('s1')]).rows.first.key;
      final second = mergeInbox([src('s2')]).rows.first.key;
      expect(first, isNot(second));
      expect(mergeInbox([src('s2')], hidden: {first}).waiting, 1);
    });

    test('inline choices need a live machine and a menu', () {
      MachineInbox src(bool live) => MachineInbox(
        id: 'a',
        name: 'A',
        live: live,
        model: model([asked('p1')]),
      );
      expect(
        mergeInbox([src(true)]).rows.first.inlineChoices.map((i) => i.label),
        ['Yes', 'No'],
      );
      expect(mergeInbox([src(false)]).rows.first.inlineChoices, isEmpty);
    });

    test('long text threshold', () {
      expect(isLongText('a' * longTextChars), isFalse);
      expect(isLongText('a' * (longTextChars + 1)), isTrue);
    });
  });

  group('view prefs', () {
    test('follow desktop is off by default and survives json', () {
      expect(const ViewPrefs().followDesktop, isFalse);
      expect(ViewPrefs.fromJson(null).followDesktop, isFalse);
      expect(ViewPrefs.fromJson({'theme': 'auto'}).followDesktop, isFalse);
      final on = const ViewPrefs().copyWith(followDesktop: true);
      expect(ViewPrefs.fromJson(on.toJson()).followDesktop, isTrue);
    });
  });

  group('pushed waiting', () {
    final t0 = DateTime(2026, 12, 14, 12);

    test('record then read, newest wins, clear is zero', () async {
      final kv = MemorySecureKv();
      expect(await recordPushedWaiting(kv, {'m': 'a', 'w': '3'}, t0), isTrue);
      expect(await recordPushedWaiting(kv, {'m': 'b', 'w': '1'}, t0), isTrue);
      expect(
        await recordPushedWaiting(kv, {
          'm': 'a',
          'k': 'clear',
        }, t0.add(const Duration(minutes: 1))),
        isTrue,
      );
      final map = await readPushedWaiting(kv, now: t0);
      expect(map['a']!.count, 0);
      expect(map['b']!.count, 1);
    });

    test('rejects bad machine or missing count', () async {
      final kv = MemorySecureKv();
      expect(
        await recordPushedWaiting(kv, {'m': 'a b', 'w': '3'}, t0),
        isFalse,
      );
      expect(await recordPushedWaiting(kv, {'m': 'a'}, t0), isFalse);
    });

    test('old entries expire', () async {
      final kv = MemorySecureKv();
      await recordPushedWaiting(kv, {'m': 'a', 'w': '2'}, t0);
      expect(
        await readPushedWaiting(kv, now: t0.add(const Duration(days: 8))),
        isEmpty,
      );
    });

    test('effective waiting prefers the newest source', () {
      final pushed = PushedWaiting(5, t0);
      expect(
        effectiveWaiting(
          cached: 1,
          cachedAt: t0.subtract(const Duration(minutes: 1)),
          pushed: pushed,
          live: false,
        ),
        5,
      );
      expect(
        effectiveWaiting(
          cached: 1,
          cachedAt: t0.add(const Duration(minutes: 1)),
          pushed: pushed,
          live: false,
        ),
        1,
      );
      expect(
        effectiveWaiting(
          cached: 1,
          cachedAt: null,
          pushed: pushed,
          live: false,
        ),
        5,
      );
      expect(
        effectiveWaiting(cached: 1, cachedAt: null, pushed: pushed, live: true),
        1,
      );
      expect(
        effectiveWaiting(cached: 2, cachedAt: t0, pushed: null, live: false),
        2,
      );
    });
  });

  group('last tabs persistence', () {
    test('json round trip, wrong version is dropped', () {
      final tabs = const LastTabs().remember('a', 't1').remember('b', 't9');
      final back = LastTabs.fromJson(tabs.toJson());
      expect(back.of('a'), 't1');
      expect(back.of('b'), 't9');
      expect(
        LastTabs.fromJson({
          'v': 0,
          'tabs': {'a': 't1'},
        }).of('a'),
        isNull,
      );
      expect(LastTabs.fromJson('junk').of('a'), isNull);
    });
  });
}
