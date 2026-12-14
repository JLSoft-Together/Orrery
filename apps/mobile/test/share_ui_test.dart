import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/share/share_model.dart';
import 'package:orrery_remote/ui/kit/kit.dart';
import 'package:orrery_remote/share/share_page.dart';
import 'package:orrery_remote/ui/chat/chat_screen.dart';
import 'package:orrery_remote/ui/run/crash_draft.dart';

import 'support/ui_fakes.dart';

Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 150));
  }
}

Harness build({bool chat = true}) => Harness(
  api: FakeMachineApi(),
  viewState: view(
    ws: workspace([
      tab('t1', [pane('a', title: 'refactor')], project: 'C:\\work\\alpha'),
    ]),
    snapshot: dashboard(),
    hello: chat ? {'chat': 1} : const {},
  ),
  linkState: linkReady,
  machines: [machine('m1', 'Dev PC'), machine('m2', 'Old PC')],
);

const SharedContent withSecret = SharedContent(
  kind: ShareKind.text,
  text: 'run it with token=abcdef123456 now',
);

void main() {
  testWidgets('offline machine is flagged and cannot be picked', (
    tester,
  ) async {
    final h = build();
    await h.pump(tester, const SharePage(content: withSecret));
    await settle(tester);
    expect(find.text('Offline'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('share-machine-m2')));
    await settle(tester);
    expect(find.byKey(const ValueKey('pane-row-a')), findsNothing);
    expect(
      tester
          .widget<OrreryButton>(find.byKey(const ValueKey('share-insert')))
          .onPressed,
      isNull,
    );
  });

  testWidgets('warns about a secret, masks it, inserts without sending', (
    tester,
  ) async {
    final h = build();
    await h.pump(tester, const SharePage(content: withSecret));
    await settle(tester);
    expect(find.textContaining('1 possible secrets'), findsOneWidget);
    expect(find.textContaining('abcdef123456'), findsNothing);
    await tester.tap(find.byKey(const ValueKey('share-machine-m1')));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('pane-row-a')));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('share-insert')));
    await settle(tester);
    expect(find.byType(ChatScreen), findsOneWidget);
    expect(h.container.read(crashDraftProvider), isEmpty);
    expect(h.api.inputs, isEmpty);
  });

  testWidgets('a machine without chat lists no session', (tester) async {
    final h = build(chat: false);
    await h.pump(tester, const SharePage(content: withSecret));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('share-machine-m1')));
    await settle(tester);
    expect(find.textContaining('No session'), findsOneWidget);
  });
}
