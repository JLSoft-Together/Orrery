import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/chat/chat_controller.dart';
import 'package:orrery_remote/ui/chat/chat_header.dart';
import 'package:orrery_remote/ui/chat/chat_screen.dart';

import 'support/ui_fakes.dart';

Map<String, dynamic> chatPage() => {
  'paneKey': 'a',
  'agent': 'claude',
  'gen': 'g1',
  'older': null,
  'items': [
    {'id': 'u1', 'k': 'me', 'seq': 1, 'rev': 0, 'text': 'hello'},
  ],
};

Harness harness({int? pct, String title = 'fix login'}) {
  final fake = FakeMachineApi()
    ..responder = (type, fields) {
      if (type == 'chat.watch') return chatPage();
      return {};
    };
  return Harness(
    api: fake,
    viewState: view(
      ws: workspace([
        tab('t1', [pane('a', title: title)], project: '/work/api'),
      ]),
      snapshot: dashboard(
        terminals: [
          {'id': 't-a', 'lastActivityAt': '2026-11-20T09:00:00Z'},
        ],
        agents: [
          if (pct != null)
            {'terminalId': 't-a', 'role': 'main', 'contextPct': pct},
        ],
      ),
      hello: {'chat': 1},
    ),
    linkState: linkReady,
  );
}

void main() {
  setUp(chatLogCache.clear);

  test('the context ring shows from 70 percent', () {
    expect(showContextRing(null), isFalse);
    expect(showContextRing(0), isFalse);
    expect(showContextRing(69), isFalse);
    expect(showContextRing(70), isTrue);
    expect(showContextRing(100), isTrue);
  });

  testWidgets('the header has back, title and one menu button', (tester) async {
    final h = harness(pct: 30);
    await h.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    expect(find.byKey(const ValueKey('chat-back')), findsOneWidget);
    expect(find.byKey(const ValueKey('chat-more')), findsOneWidget);
    expect(find.byKey(const ValueKey('chat-term-toggle')), findsNothing);
    expect(find.byType(ContextRing), findsNothing);
    expect(
      find.descendant(
        of: find.byType(ChatHeader),
        matching: find.byType(IconButton),
      ),
      findsNWidgets(2),
    );
  });

  testWidgets('the ring appears at 70 percent and above', (tester) async {
    final h = harness(pct: 72);
    await h.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    expect(find.byType(ContextRing), findsOneWidget);
    expect(find.text('72'), findsOneWidget);
  });

  testWidgets('no context data means no ring', (tester) async {
    final h = harness();
    await h.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    expect(find.byType(ContextRing), findsNothing);
  });

  testWidgets('the terminal view is reached from the menu', (tester) async {
    final h = harness();
    await h.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    await tester.tap(find.byKey(const ValueKey('chat-more')));
    await tester.pump(const Duration(milliseconds: 400));
    expect(find.byKey(const ValueKey('chat-sheet-toggle')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('chat-sheet-toggle')));
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump();
    expect(h.api.attached, ['a']);
  });

  testWidgets('the project is hidden when it repeats the title', (
    tester,
  ) async {
    final same = harness(title: 'API');
    await same.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    expect(find.text('api'), findsNothing);
    final other = harness();
    await other.pump(tester, const ChatScreen(machineId: 'm1', paneKey: 'a'));
    await tester.pump();
    expect(find.text('api'), findsOneWidget);
  });
}
