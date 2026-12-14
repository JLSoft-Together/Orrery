import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/ui/workspace/machines_state_page.dart';

import 'support/ui_fakes.dart';

Map<String, dynamic> stateReply({int agents = 1}) => {
  'ok': true,
  'data': {
    'at': 1765800000,
    'panes': 4,
    'projects': [
      {
        'name': 'Orrery',
        'branch': 'master',
        'ahead': 2,
        'behind': 1,
        'handoff': {'name': 'HANDOFF-2026-12-15-1000.md', 'at': 1765800000000},
        'pipeline': 3,
        'agents': [for (var i = 1; i <= agents; i++) 'p$i'],
      },
    ],
  },
};

Harness harnessOf(FakeMachineApi api, {Map<String, dynamic>? hello}) => Harness(
  api: api,
  viewState: view(snapshot: dashboard(), hello: hello),
  linkState: linkReady,
);

void main() {
  testWidgets('shows the card and sends ws.handoff with pane and name', (
    tester,
  ) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) => type == 'machine.state'
          ? stateReply()
          : {'ok': true, 'prefilled': true};
    final h = harnessOf(api);
    await h.pump(tester, const MachinesStatePage());
    await tester.pumpAndSettle();
    expect(find.text('4 panes'), findsOneWidget);
    expect(find.text('Orrery'), findsOneWidget);
    expect(find.text('master'), findsOneWidget);
    expect(find.text('2'), findsOneWidget);
    expect(find.text('Pipeline: 3 phases left'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('handoff-Orrery')));
    await tester.pumpAndSettle();
    final sent = api.commands.where((c) => c.$1 == 'ws.handoff').single;
    expect(sent.$2, {'paneKey': 'p1', 'name': 'HANDOFF-2026-12-15-1000.md'});
    expect(
      find.text('Filled in on the computer. Press Enter there to run.'),
      findsOneWidget,
    );
  });

  testWidgets('several agent panes ask which one', (tester) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) => type == 'machine.state'
          ? stateReply(agents: 2)
          : {'ok': true, 'prefilled': true};
    final h = harnessOf(api);
    await h.pump(tester, const MachinesStatePage());
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('handoff-Orrery')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('handoff-pane-p2')));
    await tester.pumpAndSettle();
    final sent = api.commands.where((c) => c.$1 == 'ws.handoff').single;
    expect(sent.$2!['paneKey'], 'p2');
  });

  testWidgets('a phone without full role has the button locked', (
    tester,
  ) async {
    final api = FakeMachineApi()..responder = (type, fields) => stateReply();
    final h = harnessOf(api, hello: {'role': 'chat'});
    await h.pump(tester, const MachinesStatePage());
    await tester.pumpAndSettle();
    expect(find.text('Needs Full access for this phone.'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('handoff-Orrery')));
    await tester.pumpAndSettle();
    expect(api.commands.where((c) => c.$1 == 'ws.handoff'), isEmpty);
  });

  testWidgets('error shows retry in place and recovers', (tester) async {
    var fail = true;
    final api = FakeMachineApi()
      ..responder = (type, fields) {
        if (fail) throw const RemoteCommandException('timeout');
        return stateReply();
      };
    final h = harnessOf(api);
    await h.pump(tester, const MachinesStatePage());
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('state-error')), findsOneWidget);
    fail = false;
    await tester.tap(find.byKey(const ValueKey('state-retry')));
    await tester.pumpAndSettle();
    expect(find.text('Orrery'), findsOneWidget);
    expect(find.byKey(const ValueKey('state-error')), findsNothing);
  });

  testWidgets('desktop error code shows its text', (tester) async {
    final api = FakeMachineApi()
      ..responder = (type, fields) {
        if (type == 'ws.handoff') {
          throw const RemoteCommandException('notFound');
        }
        return stateReply();
      };
    final h = harnessOf(api);
    await h.pump(tester, const MachinesStatePage());
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('handoff-Orrery')));
    await tester.pumpAndSettle();
    expect(find.byType(SnackBar), findsOneWidget);
  });
}
