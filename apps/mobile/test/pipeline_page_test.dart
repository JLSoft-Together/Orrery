import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/home_states_tile.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/ui/monitor/subagent_timeline.dart';
import 'package:orrery_remote/ui/pipeline/pipeline_page.dart';
import 'package:orrery_remote/ui/workspace/machines_state_page.dart';

import 'pipeline_model_test.dart' as model;
import 'support/ui_fakes.dart';

Map<String, dynamic> reply() => {'ok': true, 'data': model.sample()};

Harness harnessOf(FakeMachineApi api, {Map<String, dynamic>? hello}) => Harness(
  api: api,
  viewState: view(snapshot: dashboard(), hello: hello),
  linkState: linkReady,
);

const tall = Size(390, 2600);

void main() {
  testWidgets('shows columns, reasons and sends ws.merge for a package', (
    tester,
  ) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) =>
          type == 'pipeline.get' ? reply() : {'ok': true, 'prefilled': true};
    await harnessOf(api)
        .pump(tester, const PipelinePage(machineId: 'm1'), size: tall);
    await tester.pumpAndSettle();
    expect(find.text('Pipeline and work packages'), findsOneWidget);
    expect(find.text('1 of 3 phases done'), findsOneWidget);
    expect(find.text('Gate G2: approve'), findsOneWidget);
    expect(find.text('Report: partial'), findsOneWidget);
    expect(find.text('WP-3'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('pipeline-merge-api@wp3')));
    await tester.pumpAndSettle();
    final sent = api.commands.where((c) => c.$1 == 'ws.merge').single;
    expect(sent.$2, {'paneKey': 'p1', 'n': '3'});
    expect(
      find.text('Typed on the computer. Press Enter there to merge.'),
      findsOneWidget,
    );
  });

  testWidgets('a phone without full role cannot merge', (tester) async {
    final api = FakeMachineApi()..responder = (type, fields) => reply();
    await harnessOf(
      api,
      hello: {'role': 'view'},
    ).pump(tester, const PipelinePage(machineId: 'm1'), size: tall);
    await tester.pumpAndSettle();
    expect(find.text('Merge needs Full access.'), findsOneWidget);
    await tester.tap(
      find.byKey(const ValueKey('pipeline-merge-api@wp3')),
      warnIfMissed: false,
    );
    await tester.pumpAndSettle();
    expect(api.commands.where((c) => c.$1 == 'ws.merge'), isEmpty);
  });

  testWidgets('error shows retry in place and recovers', (tester) async {
    var fail = true;
    final api = FakeMachineApi()
      ..responder = (type, fields) {
        if (fail) throw const RemoteCommandException('timeout');
        return reply();
      };
    await harnessOf(api)
        .pump(tester, const PipelinePage(machineId: 'm1'), size: tall);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('pipeline-error')), findsOneWidget);
    fail = false;
    await tester.tap(find.byKey(const ValueKey('pipeline-retry')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('pipeline-error')), findsNothing);
    expect(find.text('WP-3'), findsOneWidget);
  });

  testWidgets('no pipeline shows the empty state', (tester) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) => {
        'ok': true,
        'data': {'projects': []},
      };
    await harnessOf(api).pump(tester, const PipelinePage(machineId: 'm1'));
    await tester.pumpAndSettle();
    expect(
      find.text('No pipeline or work package in the projects of open panes.'),
      findsOneWidget,
    );
  });

  testWidgets('home tile opens the machine status page', (tester) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) => {
        'ok': true,
        'data': {'at': 1, 'panes': 0, 'projects': []},
      };
    await harnessOf(api).pump(tester, const HomeStatesTile());
    await tester.tap(find.byKey(const ValueKey('home-states')));
    await tester.pumpAndSettle();
    expect(find.byType(MachinesStatePage), findsOneWidget);
  });

  testWidgets('timeline strip lists sub-agents with status text', (
    tester,
  ) async {
    final snapshot = dashboard(
      agents: [
        {'id': 'm', 'terminalId': 't1', 'role': 'main', 'status': 'completed'},
        {
          'id': 's1',
          'terminalId': 't1',
          'role': 'subagent',
          'parentId': 'm',
          'type': 'Explore',
          'status': 'completed',
          'startedAt': '2026-12-15T10:00:00.000Z',
          'completedAt': '2026-12-15T10:05:00.000Z',
        },
      ],
    );
    final h = Harness(
      api: FakeMachineApi(),
      viewState: view(snapshot: snapshot),
      linkState: linkReady,
    );
    await h.pump(
      tester,
      const Scaffold(
        body: SubagentTimelineStrip(machineId: 'm1', terminalId: 't1'),
      ),
    );
    await tester.pump();
    expect(find.text('Sub-agents over time (1)'), findsOneWidget);
    expect(find.byKey(const ValueKey('timeline-bars')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('timeline-toggle')));
    await tester.pump();
    expect(find.byKey(const ValueKey('timeline-bars')), findsOneWidget);
    expect(find.text('Explore'), findsOneWidget);
    expect(find.text('Done'), findsOneWidget);
  });

  testWidgets('timeline strip hides when the pane has no sub-agent', (
    tester,
  ) async {
    final h = Harness(
      api: FakeMachineApi(),
      viewState: view(snapshot: dashboard()),
      linkState: linkReady,
    );
    await h.pump(
      tester,
      const Scaffold(
        body: SubagentTimelineStrip(machineId: 'm1', terminalId: 't1'),
      ),
    );
    await tester.pump();
    expect(find.byKey(const ValueKey('timeline-toggle')), findsNothing);
  });
}
