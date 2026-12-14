import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/model/machine_state_model.dart';

void main() {
  test('parses a full reply', () {
    final s = MachineState.fromReply({
      'ok': true,
      'data': {
        'at': 1765800000,
        'panes': 5,
        'projects': [
          {
            'name': 'Orrery',
            'branch': 'master',
            'ahead': 2,
            'behind': 0,
            'handoff': {
              'name': 'HANDOFF-2026-12-15-1000.md',
              'at': 1765800000000,
            },
            'pipeline': 3,
            'agents': ['p1', 'p2'],
          },
        ],
      },
    })!;
    expect(s.panes, 5);
    final p = s.projects.single;
    expect(p.branch, 'master');
    expect(p.ahead, 2);
    expect(p.behind, 0);
    expect(p.pipeline, 3);
    expect(p.agents, ['p1', 'p2']);
    expect(p.canHandoff, isTrue);
    expect(p.hasSync, isTrue);
  });

  test('bad fields are dropped, not thrown', () {
    final s = MachineState.parse({
      'panes': 'x',
      'projects': [
        'nope',
        {'name': ''},
        {
          'name': 'A' * 200,
          'branch': 5,
          'ahead': 'many',
          'behind': -3,
          'handoff': {'name': '../etc/passwd', 'at': 1},
          'pipeline': 'x',
          'agents': ['ok', 7, 'bad key!', 'ok', ''],
        },
      ],
    })!;
    expect(s.panes, 0);
    final p = s.projects.single;
    expect(p.name.length, 80);
    expect(p.branch, isNull);
    expect(p.ahead, isNull);
    expect(p.behind, isNull);
    expect(p.hasSync, isFalse);
    expect(p.handoff, isNull);
    expect(p.pipeline, 0);
    expect(p.agents, ['ok']);
    expect(p.canHandoff, isFalse);
  });

  test('max 6 projects and non-map is null', () {
    final s = MachineState.parse({
      'projects': [
        for (var i = 0; i < 9; i++) {'name': 'p$i'},
      ],
    })!;
    expect(s.projects, hasLength(6));
    expect(MachineState.parse('x'), isNull);
    expect(MachineState.parse(null), isNull);
  });

  test('latest handoff picks the newest', () {
    final s = MachineState.parse({
      'projects': [
        {
          'name': 'a',
          'handoff': {'name': 'HANDOFF-a.md', 'at': 100},
        },
        {
          'name': 'b',
          'handoff': {'name': 'HANDOFF-b.md', 'at': 300},
        },
        {
          'name': 'c',
          'handoff': {'name': 'HANDOFF-c.md', 'at': 200},
        },
      ],
    })!;
    expect(s.latestHandoff!.name, 'HANDOFF-b.md');
  });

  test('role: missing means full', () {
    expect(canHandoffRole(null), isTrue);
    expect(canHandoffRole({'role': 'full'}), isTrue);
    expect(canHandoffRole({'role': 'chat'}), isFalse);
    expect(canHandoffRole({'role': 'view'}), isFalse);
  });

  test('targets fall back to the pane key', () {
    final t = handoffTargets(['a', 'b'], {'a': 'Claude 1'});
    expect(t.map((e) => e.title), ['Claude 1', 'b']);
  });
}
