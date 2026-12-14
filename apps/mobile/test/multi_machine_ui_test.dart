import 'package:flutter/material.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/providers.dart';
import 'package:orrery_remote/app/home_page.dart';
import 'package:orrery_remote/ui/monitor/view_prefs.dart';
import 'package:orrery_remote/ui/ui_providers.dart';
import 'package:orrery_remote/ui/workspace/all_inbox_page.dart';
import 'package:orrery_remote/ui/workspace/workspace_page.dart';

import 'support/ui_fakes.dart';

Map<String, dynamic> menuWorkspace() => workspace([
  tab('t1', [
    {
      ...pane('a', title: 'agent', rail: 'asked', attention: 'waiting'),
      'menu': {
        'sig': 'sg1',
        'kind': 'permission',
        'question': 'Allow this long command to run in the project folder?',
        'items': [
          {'index': 1, 'label': 'Yes'},
          {'index': 2, 'label': 'No'},
        ],
      },
    },
  ], project: '/w/alpha'),
]);

class TwoHarness extends Harness {
  TwoHarness({
    required super.api,
    required super.viewState,
    required super.linkState,
    super.machines,
  });

  @override
  List<Override> get overrides => [
    ...super.overrides,
    for (final m in machines ?? const [])
      latencyProvider(m.id).overrideWith((ref) => const Stream<int>.empty()),
    for (final m in machines ?? const [])
      if (m.id != id)
        machineApiProvider(m.id).overrideWithValue(FakeMachineApi()),
  ];
}

Harness twoMachines() => TwoHarness(
  api: FakeMachineApi(),
  viewState: view(ws: menuWorkspace(), snapshot: dashboard()),
  linkState: linkReady,
  machines: [machine('m1', 'Dev PC'), machine('m2', 'Mac')],
);

void main() {
  testWidgets('home strip counts every machine and opens the merged list', (
    tester,
  ) async {
    final h = twoMachines();
    await h.pump(tester, const HomePage());
    await tester.pumpAndSettle();
    expect(find.text('2 waiting on you'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('all-waiting-strip')));
    await tester.pumpAndSettle();
    expect(find.byType(AllInboxPage), findsOneWidget);
    expect(find.text('Dev PC'), findsOneWidget);
    expect(find.text('Mac'), findsOneWidget);
    expect(
      find.text('Allow this long command to run in the project folder?'),
      findsNWidgets(2),
    );
  });

  testWidgets('answering in place sends ws.menu and drops the count', (
    tester,
  ) async {
    final h = twoMachines();
    await h.pump(tester, const AllInboxPage());
    await tester.pumpAndSettle();
    final yes = find.byWidgetPredicate(
      (w) =>
          w.key is ValueKey<String> &&
          (w.key! as ValueKey<String>).value.startsWith('all-pick-m1|') &&
          (w.key! as ValueKey<String>).value.endsWith('-1'),
    );
    expect(yes, findsOneWidget);
    await tester.tap(yes);
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump(const Duration(seconds: 3));
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump();
    await tester.pump();
    final sent = h.api.commands.where((c) => c.$1 == 'ws.menu').toList();
    expect(sent.length, 1);
    expect(sent.first.$2, {'paneKey': 'a', 'sig': 'sg1', 'index': 1});
    expect(find.text('Dev PC'), findsNothing);
    expect(find.text('Mac'), findsOneWidget);
  });

  testWidgets('offline machine rows offer open pane but no inline choices', (
    tester,
  ) async {
    final h = twoMachines();
    await h.pump(tester, const AllInboxPage());
    await tester.pumpAndSettle();
    final offlinePicks = find.byWidgetPredicate(
      (w) =>
          w.key is ValueKey<String> &&
          (w.key! as ValueKey<String>).value.startsWith('all-pick-m2|'),
    );
    expect(offlinePicks, findsNothing);
    expect(find.text('Old data, open the pane to refresh'), findsOneWidget);
    expect(find.text('Open pane'), findsNWidgets(2));
  });

  testWidgets('workspace chip shows the machine and waiting on the others', (
    tester,
  ) async {
    final h = twoMachines();
    await h.pump(tester, const WorkspacePage(machineId: 'm1'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('machine-switch-chip')), findsOneWidget);
    expect(find.text('Dev PC'), findsOneWidget);
    expect(find.byKey(const ValueKey('machine-switch-others')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('machine-switch-chip')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('machine-switch-m1')), findsOneWidget);
    expect(find.byKey(const ValueKey('machine-switch-m2')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('machine-switch-m2')));
    await tester.pumpAndSettle();
    expect(h.container.read(activeMachineProvider), 'm2');
    expect(find.text('Mac'), findsWidgets);
  });

  testWidgets('theme and locale follow the phone unless Follow is on', (
    tester,
  ) async {
    final h = Harness(
      api: FakeMachineApi(),
      viewState: view(
        ws: menuWorkspace(),
        hello: {
          'locale': 'vi',
          'theme': {'mode': 'dark'},
        },
      ),
      linkState: linkReady,
    );
    await h.pump(tester, const SizedBox());
    final c = h.container;
    c.read(activeMachineProvider.notifier).select('m1');
    expect(c.read(remoteLocaleProvider), isNull);
    expect(c.read(remoteThemeProvider).mode, ThemeMode.system);
    c.read(viewPrefsProvider.notifier).setFollowDesktop(true);
    expect(c.read(remoteLocaleProvider), const Locale('vi'));
    expect(c.read(remoteThemeProvider).mode, ThemeMode.dark);
    c.read(viewPrefsProvider.notifier).setLanguage('en');
    c.read(viewPrefsProvider.notifier).setTheme('light');
    expect(c.read(remoteLocaleProvider), const Locale('en'));
    expect(c.read(remoteThemeProvider).mode, ThemeMode.light);
  });
}
