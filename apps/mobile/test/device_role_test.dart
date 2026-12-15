import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/device_role.dart';
import 'package:orrery_remote/remote/store.dart';
import 'package:orrery_remote/ui/chat/chat_composer.dart';
import 'package:orrery_remote/remote/role_provider.dart';
import 'package:orrery_remote/ui/viewers/run_models.dart';
import 'package:orrery_remote/ui/viewers/run_widgets.dart';

import 'support/ui_fakes.dart';

void main() {
  test('parse: missing is full, unknown is view', () {
    expect(parseDeviceRole(null), DeviceRole.full);
    expect(parseDeviceRole('full'), DeviceRole.full);
    expect(parseDeviceRole('chat'), DeviceRole.chat);
    expect(parseDeviceRole('view'), DeviceRole.view);
    expect(parseDeviceRole('admin'), DeviceRole.view);
    expect(parseDeviceRole(3), DeviceRole.view);
    expect(roleOfHelloMap(null), DeviceRole.full);
    expect(roleOfHelloMap({'caps': []}), DeviceRole.full);
    expect(roleOfHelloMap({'role': 'chat'}), DeviceRole.chat);
  });

  test('canChat and canFull', () {
    expect(DeviceRole.view.canChat, isFalse);
    expect(DeviceRole.chat.canChat, isTrue);
    expect(DeviceRole.chat.canFull, isFalse);
    expect(DeviceRole.full.canFull, isTrue);
  });

  test('shell text needs full, other text needs chat', () {
    expect(isShellText('!ls'), isTrue);
    expect(isShellText('  !ls'), isTrue);
    expect(isShellText('hello !'), isFalse);
    expect(canSendText(DeviceRole.chat, '!ls'), isFalse);
    expect(canSendText(DeviceRole.chat, 'hi'), isTrue);
    expect(canSendText(DeviceRole.view, 'hi'), isFalse);
    expect(canSendText(DeviceRole.full, '!ls'), isTrue);
    expect(isRoleDenied('role'), isTrue);
    expect(isRoleDenied(null), isFalse);
  });

  test('store updates role from device.role and keeps hello', () {
    final store = MachineStore(
      machineId: 'm1',
      commander: (type, [fields]) async => <String, dynamic>{'ok': true},
      now: () => DateTime(2026, 12, 15),
    );
    store.handleEvent({
      't': 'hello',
      'caps': ['chat'],
      'role': 'full',
    });
    expect(roleOfHelloMap(store.view.hello), DeviceRole.full);
    store.handleEvent({'t': 'device.role', 'role': 'chat'});
    expect(roleOfHelloMap(store.view.hello), DeviceRole.chat);
    expect(store.view.hello!['caps'], ['chat']);
    store.handleEvent({'t': 'device.role', 'role': 5});
    expect(roleOfHelloMap(store.view.hello), DeviceRole.chat);
  });

  testWidgets('provider follows the view hello', (tester) async {
    final h = Harness(
      api: FakeMachineApi(),
      viewState: view(snapshot: dashboard(), hello: {'role': 'view'}),
      linkState: linkReady,
    );
    late WidgetRef captured;
    await h.pump(
      tester,
      Consumer(
        builder: (context, ref, _) {
          captured = ref;
          return const SizedBox();
        },
      ),
    );
    expect(captured.read(machineRoleProvider('m1')), DeviceRole.view);
  });

  group('composer lock', () {
    Harness harness() => Harness(
      api: FakeMachineApi(),
      viewState: view(snapshot: dashboard(), hello: const {}),
      linkState: linkReady,
    );

    Future<void> pumpComposer(
      WidgetTester tester, {
      required bool enabled,
      required bool canShell,
      required List<String> sent,
    }) => harness().pump(
      tester,
      Scaffold(
        body: Column(
          children: [
            const Spacer(),
            ChatComposer(
              hint: 'Message',
              enabled: enabled,
              canShell: canShell,
              working: false,
              onSend: (text, authed) async {
                sent.add(text);
                return true;
              },
              onStop: () {},
            ),
          ],
        ),
      ),
    );

    testWidgets('chat role sends text but not a bang line', (tester) async {
      final sent = <String>[];
      await pumpComposer(tester, enabled: true, canShell: false, sent: sent);
      await tester.enterText(find.byType(TextField), '!ls');
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('chat-send')));
      await tester.pumpAndSettle();
      expect(sent, isEmpty);
      expect(
        find.text('Messages starting with ! need Full access on the computer'),
        findsOneWidget,
      );
      await tester.pumpAndSettle(const Duration(seconds: 5));
      await tester.enterText(find.byType(TextField), 'hello');
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('chat-send')));
      await tester.pumpAndSettle();
      expect(sent, ['hello']);
    });

    testWidgets('view role cannot type or send', (tester) async {
      final sent = <String>[];
      await pumpComposer(tester, enabled: false, canShell: false, sent: sent);
      final field = tester.widget<TextField>(find.byType(TextField));
      expect(field.enabled, isFalse);
      await tester.tap(find.byKey(const ValueKey('chat-send')));
      await tester.pump();
      expect(sent, isEmpty);
    });
  });

  testWidgets('run session card disables stop and reload without full', (
    tester,
  ) async {
    await Harness(
      api: FakeMachineApi(),
      viewState: view(snapshot: dashboard(), hello: const {}),
      linkState: linkReady,
    ).pump(
      tester,
      Scaffold(
        body: RunSessionCard(
          session: const RunSessionInfo(
            id: 's1',
            configName: 'app',
            state: 'running',
            cwd: '/p',
          ),
          lines: const [],
          onStop: null,
          onReload: null,
        ),
      ),
    );
    expect(
      tester
          .widget<OutlinedButton>(find.byKey(const ValueKey('run-hot')))
          .onPressed,
      isNull,
    );
    expect(
      tester
          .widget<OutlinedButton>(find.byKey(const ValueKey('run-stop')))
          .onPressed,
      isNull,
    );
  });
}
