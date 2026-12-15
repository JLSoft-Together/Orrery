import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/monitor/subagent_timeline_model.dart';
import 'package:orrery_remote/ui/model/workspace_model.dart';
import 'package:orrery_remote/ui/pipeline/pipeline_model.dart';

Map<String, dynamic> sample() => {
  'projects': [
    {
      'name': 'api',
      'pane': 'p1',
      'pipelines': [
        {
          'id': 'pipeline',
          'kind': 'v120',
          'status': 'waiting',
          'waiting': {'gate': 'G2', 'note': 'approve'},
          'phases': [
            {'id': 'w1', 'status': 'done'},
            {'id': 'w2', 'status': 'running'},
            {'id': 'w3', 'status': 'todo'},
          ],
        },
      ],
      'wps': [
        {
          'n': '3',
          'report': 'PARTIAL',
          'pane': 'p2',
          'diff': {
            'files': 2,
            'added': 10,
            'removed': 1,
            'ahead': 1,
            'merged': false,
          },
        },
        {'n': '5'},
        {
          'n': '7',
          'report': 'DONE',
          'diff': {
            'files': 1,
            'added': 1,
            'removed': 0,
            'ahead': 0,
            'merged': true,
          },
        },
      ],
    },
  ],
};

void main() {
  test('cards land in columns with waiting reasons first', () {
    final data = PipelineData.parse(sample())!;
    final cards = data.cards;
    expect(cards.map((c) => (c.label, c.column)).toList(), [
      ('w2', PipelineColumn.waiting),
      ('WP-3', PipelineColumn.waiting),
      ('w3', PipelineColumn.todo),
      ('WP-5', PipelineColumn.todo),
      ('w1', PipelineColumn.done),
      ('WP-7', PipelineColumn.done),
    ]);
    expect(cards[0].reason, ReasonKind.gate);
    expect(cards[0].reasonNote, 'G2: approve');
    expect(cards[0].pane, 'p1');
    expect(cards[1].reason, ReasonKind.partial);
    expect(data.done, 1);
    expect(data.total, 3);
  });

  test(
    'only an unmerged package with changes offers merge, through a pane',
    () {
      final cards = PipelineData.parse(sample())!.cards;
      final wp3 = cards.firstWhere((c) => c.label == 'WP-3');
      final wp7 = cards.firstWhere((c) => c.label == 'WP-7');
      expect(wp3.canMerge, isTrue);
      expect(wp3.mergeN, '3');
      expect(wp3.mergePane, 'p1');
      expect(wp7.canMerge, isFalse);
    },
  );

  test('failed phases and stopped pipelines wait, bad input is dropped', () {
    final data = PipelineData.parse({
      'projects': [
        {
          'name': 'web',
          'pipelines': [
            {
              'id': 'one',
              'status': 'stopped',
              'phases': [
                {'id': 'a', 'status': 'running'},
                {'id': 'b', 'status': 'todo'},
                {'id': '', 'status': 'done'},
              ],
            },
            {
              'id': 'two',
              'phases': [
                {'id': 'f', 'status': 'failed', 'note': 'tests red'},
              ],
            },
            {'phases': []},
          ],
          'wps': [
            {'n': '../x'},
            {'n': '1', 'pane': 'bad key'},
          ],
        },
        {'name': '', 'pipelines': []},
        'junk',
      ],
    })!;
    expect(data.projects.length, 1);
    expect(data.projects.single.pipelines.length, 2);
    final cards = data.cards;
    expect(cards.first.reason, ReasonKind.failed);
    expect(cards.first.reasonNote, 'tests red');
    expect(
      cards.where((c) => c.reason == ReasonKind.stopped).single.label,
      'a',
    );
    expect(cards.firstWhere((c) => c.label == 'WP-1').pane, isNull);
    expect(PipelineData.parse('x'), isNull);
  });

  test('subagent timeline keeps name, status and times only', () {
    const t0 = '2026-12-15T10:00:00.000Z';
    final base = DateTime.parse(t0).millisecondsSinceEpoch;
    final tl = parseSubTimeline(
      {
        'agents': [
          {'id': 'm', 'terminalId': 't1', 'role': 'main', 'status': 'working'},
          {
            'id': 's1',
            'terminalId': 't1',
            'role': 'subagent',
            'parentId': 'm',
            'type': 'Explore',
            'description': 'secret prompt text',
            'status': 'completed',
            'startedAt': t0,
            'completedAt': '2026-12-15T10:00:30.000Z',
          },
          {
            'id': 's2',
            'terminalId': 't1',
            'role': 'subagent',
            'parentId': 's1',
            'name': 'child',
            'status': 'working',
            'startedAt': '2026-12-15T10:00:10.000Z',
          },
          {
            'id': 'x',
            'terminalId': 't2',
            'role': 'subagent',
            'startedAt': t0,
            'status': 'working',
          },
        ],
      },
      't1',
      base + 60000,
    )!;
    expect(tl.bars.map((b) => b.label).toList(), ['Explore', 'child']);
    expect(tl.bars[0].rail, RailState.done);
    expect(tl.bars[0].length, const Duration(seconds: 30));
    expect(tl.bars[1].running, isTrue);
    expect(tl.bars[1].depth, 1);
    expect(tl.bars[1].rail, RailState.working);
    expect(tl.running, 1);
    expect(tl.fromMs, base);
    expect(tl.toMs, base + 60000);
    expect(tl.bars[0].toString().contains('secret'), isFalse);
    expect(parseSubTimeline(null, 't1', base), isNull);
    expect(parseSubTimeline({'agents': []}, 't1', base)!.bars, isEmpty);
  });
}
