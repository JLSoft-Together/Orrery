import 'package:flutter/material.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/home_page.dart';
import 'package:orrery_remote/remote/last_machine.dart';
import 'package:orrery_remote/remote/machines.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/chat/chat_home_page.dart';
import 'package:orrery_remote/ui/machine_api.dart';
import 'package:orrery_remote/ui/ui_providers.dart';
import 'package:orrery_remote/ui/workspace/workspace_page.dart';

import 'support/ui_fakes.dart';
import 'support/ui_samples.dart';

class TwoMachines extends Harness {
  TwoMachines({
    required super.api,
    required super.viewState,
    required this.store,
  }) : super(
         linkState: linkReady,
         machines: [machine('m1', 'Dev PC'), machine('m2', 'Mac mini')],
       );

  final MemoryLastMachineStore store;

  @override
  List<Override> get overrides => [
    ...super.overrides,
    machineApiProvider('m2').overrideWithValue(api as MachineApi),
    lastMachineStoreProvider.overrideWithValue(store),
  ];
}

Machine revoked(String id) => machine(id, 'Old $id').copyWith(revoked: true);

Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 200));
  }
}

void main() {
  group('launchMachineId', () {
    final a = machine('a', 'A');
    final b = machine('b', 'B');

    test('no machine opens the pairing list', () {
      expect(launchMachineId([], null), isNull);
      expect(launchMachineId([], 'a'), isNull);
    });

    test('the last opened machine wins', () {
      expect(launchMachineId([a, b], 'b'), 'b');
      expect(launchMachineId([a, b], 'a'), 'a');
    });

    test('one usable machine opens directly even with no memory', () {
      expect(launchMachineId([a], null), 'a');
      expect(launchMachineId([a, revoked('r')], null), 'a');
    });

    test('several machines and no memory fall back to the list', () {
      expect(launchMachineId([a, b], null), isNull);
      expect(launchMachineId([a, b], 'gone'), isNull);
    });

    test('a revoked last machine falls back', () {
      final r = revoked('r');
      expect(launchMachineId([a, b, r], 'r'), isNull);
      expect(launchMachineId([a, r], 'r'), 'a');
    });

    test('a machine without chat support uses the list', () {
      expect(launchMachineId([a], null, chatReady: (_) => false), isNull);
      expect(launchMachineId([a], null, chatReady: (_) => true), 'a');
    });
  });

  test('the store round trips through secure kv', () async {
    final store = KvLastMachineStore(MemorySecureKv());
    expect(await store.read(), isNull);
    await store.write('m2');
    expect(await store.read(), 'm2');
  });

  testWidgets(
    'the pill opens the machine sheet, a pick switches and remembers',
    (tester) async {
      final store = MemoryLastMachineStore();
      final h = TwoMachines(
        api: FakeMachineApi(),
        viewState: view(
          ws: sample(),
          snapshot: dashboard(),
          hello: {'chat': 1},
        ),
        store: store,
      );
      await h.pump(tester, const ChatHomePage(machineId: 'm1'));
      await tester.tap(find.byKey(const ValueKey('home-machine')));
      await settle(tester);
      expect(find.byKey(const ValueKey('machine-pick-m1')), findsOneWidget);
      expect(find.byKey(const ValueKey('machine-pick-m2')), findsOneWidget);
      expect(find.byKey(const ValueKey('machine-pair')), findsOneWidget);
      expect(find.byKey(const ValueKey('machine-manage')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('machine-pick-m2')));
      await settle(tester);
      expect(h.container.read(activeMachineProvider), 'm2');
      expect(store.value, 'm2');
      expect(find.byType(WorkspacePage), findsOneWidget);
      expect(find.text('Mac mini'), findsOneWidget);
    },
  );

  testWidgets('picking the current machine only closes the sheet', (
    tester,
  ) async {
    final store = MemoryLastMachineStore();
    final h = TwoMachines(
      api: FakeMachineApi(),
      viewState: view(ws: sample(), snapshot: dashboard(), hello: {'chat': 1}),
      store: store,
    );
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('home-machine')));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('machine-pick-m1')));
    await settle(tester);
    expect(store.value, isNull);
    expect(find.byKey(const ValueKey('machine-pair')), findsNothing);
    expect(find.byType(WorkspacePage), findsNothing);
  });

  testWidgets('manage opens the machine list', (tester) async {
    final h = TwoMachines(
      api: FakeMachineApi(),
      viewState: view(ws: sample(), snapshot: dashboard(), hello: {'chat': 1}),
      store: MemoryLastMachineStore(),
    );
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('home-machine')));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('machine-manage')));
    await settle(tester);
    expect(find.byType(HomePage), findsOneWidget);
  });

  testWidgets('a revoked machine is not offered in the sheet', (tester) async {
    final h = Harness(
      api: FakeMachineApi(),
      viewState: view(ws: sample(), snapshot: dashboard(), hello: {'chat': 1}),
      linkState: linkReady,
      machines: [machine('m1', 'Dev PC'), revoked('m9')],
    );
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('home-machine')));
    await settle(tester);
    expect(find.byKey(const ValueKey('machine-pick-m9')), findsNothing);
  });
}
