import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/chat/chat_home_page.dart';
import 'package:orrery_remote/ui/chat/chat_home_search.dart';

import 'support/ui_fakes.dart';

Harness harness(int sessions) => Harness(
  api: FakeMachineApi(),
  viewState: view(
    ws: workspace([
      tab('t1', [
        for (var i = 0; i < sessions; i++) pane('p$i', title: 'session $i'),
      ], project: '/work/api'),
    ]),
    snapshot: dashboard(),
  ),
  linkState: linkReady,
);

void main() {
  test('search shows only above 8 sessions or while a query is typed', () {
    expect(showInboxSearch(8, ''), isFalse);
    expect(showInboxSearch(9, ''), isTrue);
    expect(showInboxSearch(2, 'api'), isTrue);
    expect(showInboxSearch(2, '  '), isFalse);
  });

  testWidgets('the header is the machine pill plus two buttons, no big title', (
    tester,
  ) async {
    final h = harness(3);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.byKey(const ValueKey('home-machine')), findsOneWidget);
    expect(find.byKey(const ValueKey('home-more')), findsOneWidget);
    expect(find.byKey(const ValueKey('home-new')), findsOneWidget);
    expect(find.byKey(const ValueKey('home-search')), findsNothing);
    expect(find.byKey(const ValueKey('home-new-shell')), findsNothing);
    expect(find.byType(IconButton), findsNWidgets(2));
    expect(find.text('Inbox'), findsNothing);
    expect(find.byKey(const ValueKey('home-search-input')), findsNothing);
  });

  testWidgets('with many sessions the search starts hidden above the list', (
    tester,
  ) async {
    final h = harness(14);
    await h.pump(
      tester,
      const ChatHomePage(machineId: 'm1'),
      size: const Size(390, 520),
    );
    await tester.pump();
    await tester.pump();
    final scroll = tester.state<ScrollableState>(
      find
          .descendant(
            of: find.byKey(const ValueKey('chat-home-list')),
            matching: find.byType(Scrollable),
          )
          .first,
    );
    expect(scroll.position.pixels, inboxSearchHeight);
    await tester.drag(
      find.byKey(const ValueKey('chat-home-list')),
      const Offset(0, 200),
    );
    await tester.pump();
    expect(scroll.position.pixels, 0);
    expect(find.byKey(const ValueKey('home-search-input')), findsOneWidget);
    await tester.enterText(
      find.byKey(const ValueKey('home-search-input')),
      'session 13',
    );
    await tester.pump();
    expect(find.byKey(const ValueKey('chat-row-p13')), findsOneWidget);
    expect(find.byKey(const ValueKey('chat-row-p2')), findsNothing);
  });

  testWidgets('a short list never hides the search field', (tester) async {
    final h = harness(9);
    await h.pump(
      tester,
      const ChatHomePage(machineId: 'm1'),
      size: const Size(390, 1600),
    );
    await tester.pump();
    await tester.pump();
    expect(find.byKey(const ValueKey('home-search-input')), findsOneWidget);
  });
}
