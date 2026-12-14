import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/chat/chat_home_page.dart';
import 'package:orrery_remote/ui/chat/chat_row_menu.dart';
import 'package:orrery_remote/ui/model/workspace_model.dart';
import 'package:orrery_remote/remote/protocol.dart';

import 'support/ui_fakes.dart';

Map<String, dynamic> menuJson(
  String sig, {
  List<Map<String, dynamic>>? items,
  String question = 'Proceed?',
}) => {
  'sig': sig,
  'kind': 'ask',
  'question': question,
  'items':
      items ??
      [
        {'index': 1, 'label': 'Yes'},
        {'index': 2, 'label': 'No'},
      ],
  'numbered': true,
  'confident': true,
};

Map<String, dynamic> askedPane(
  String key, {
  Map<String, dynamic>? menu,
  String rail = 'asked',
}) {
  final p = pane(key, title: 'pane $key', rail: rail, attention: 'waiting');
  if (menu != null) p['menu'] = menu;
  return p;
}

PaneInfo parsed(Map<String, dynamic> p) => WorkspaceModel.parse(
  workspace([
    tab('t1', [p]),
  ]),
).panes.first;

Harness harness(
  List<Map<String, dynamic>> panes, {
  FakeMachineApi? api,
  bool ready = true,
}) => Harness(
  api: api ?? FakeMachineApi(),
  viewState: view(
    ws: workspace([tab('t1', panes, project: '/work/api')]),
    snapshot: dashboard(),
  ),
  linkState: ready ? linkReady : linkOffline,
);

Future<void> settle(WidgetTester tester) async {
  await tester.pump(const Duration(seconds: 3));
  await tester.pump(const Duration(milliseconds: 400));
  await tester.pump();
}

Iterable<(String, JsonMap?)> menuCommands(Harness h) =>
    h.api.commands.where((c) => c.$1 == 'ws.menu');

void main() {
  group('rowMenuPlan', () {
    test('two or three simple choices show inline', () {
      final two = rowMenuPlan(parsed(askedPane('a', menu: menuJson('s1'))))!;
      expect(two.inline, isTrue);
      expect(two.choices.map((c) => c.label), ['Yes', 'No']);
      final three = rowMenuPlan(
        parsed(
          askedPane(
            'a',
            menu: menuJson(
              's2',
              items: [
                {'index': 1, 'label': 'Yes'},
                {'index': 2, 'label': 'Yes, always'},
                {'index': 3, 'label': 'No'},
              ],
            ),
          ),
        ),
      )!;
      expect(three.choices.length, 3);
    });

    test('more than three choices fall back to opening the chat', () {
      final plan = rowMenuPlan(
        parsed(
          askedPane(
            'a',
            menu: menuJson(
              's1',
              items: [
                for (var i = 1; i <= 4; i++) {'index': i, 'label': 'Option $i'},
              ],
            ),
          ),
        ),
      )!;
      expect(plan.inline, isFalse);
    });

    test('the free text option is not a button', () {
      final plan = rowMenuPlan(
        parsed(
          askedPane(
            'a',
            menu: menuJson(
              's1',
              items: [
                {'index': 1, 'label': 'Yes'},
                {'index': 2, 'label': 'No'},
                {'index': 3, 'label': 'Type something', 'other': true},
              ],
            ),
          ),
        ),
      )!;
      expect(plan.choices.map((c) => c.item.index), [1, 2]);
    });

    test('multi select and submit menus are not inline', () {
      final plan = rowMenuPlan(
        parsed(
          askedPane(
            'a',
            menu: menuJson(
              's1',
              items: [
                {'index': 1, 'label': 'A', 'checked': false},
                {'index': 2, 'label': 'Submit', 'submit': true},
              ],
            ),
          ),
        ),
      )!;
      expect(plan.inline, isFalse);
    });

    test('labels are cut to 24 characters', () {
      final plan = rowMenuPlan(
        parsed(
          askedPane(
            'a',
            menu: menuJson(
              's1',
              items: [
                {'index': 1, 'label': 'x' * 40},
              ],
            ),
          ),
        ),
      )!;
      expect(plan.choices.single.label.length, 24);
    });

    test('no plan without a menu or when the pane is not waiting', () {
      expect(rowMenuPlan(parsed(askedPane('a'))), isNull);
      expect(
        rowMenuPlan(parsed(askedPane('a', menu: menuJson('s'), rail: 'idle'))),
        isNull,
      );
    });
  });

  testWidgets('a tap shows Undo, and the answer goes out after 3 seconds', (
    tester,
  ) async {
    final h = harness([askedPane('a', menu: menuJson('s1'))]);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.byKey(const ValueKey('row-reply-1')), findsOneWidget);
    expect(find.byKey(const ValueKey('row-reply-2')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('row-reply-2')));
    await tester.pump();
    expect(find.text('Picked No'), findsOneWidget);
    expect(menuCommands(h), isEmpty);
    await tester.pump(const Duration(seconds: 2));
    expect(menuCommands(h), isEmpty);
    await settle(tester);
    expect(menuCommands(h).length, 1);
    expect(menuCommands(h).single.$2, {
      'paneKey': 'a',
      'sig': 's1',
      'index': 2,
    });
    expect(find.text('Sent No'), findsOneWidget);
  });

  testWidgets('Undo within 3 seconds sends nothing', (tester) async {
    final h = harness([askedPane('a', menu: menuJson('s1'))]);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('row-reply-1')));
    await tester.pump();
    await tester.tap(find.byKey(const ValueKey('chat-menu-undo')));
    await settle(tester);
    expect(menuCommands(h), isEmpty);
    expect(find.byKey(const ValueKey('row-reply-1')), findsOneWidget);
  });

  testWidgets('a changed question cancels the pending answer', (tester) async {
    final h = harness([askedPane('a', menu: menuJson('s1'))]);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('row-reply-1')));
    await tester.pump();
    h.viewNotifier.emit(
      view(
        ws: workspace([
          tab('t1', [
            askedPane('a', menu: menuJson('s2')),
          ], project: '/work/api'),
        ]),
        snapshot: dashboard(),
      ),
    );
    await tester.pump();
    await tester.pump();
    await settle(tester);
    expect(menuCommands(h), isEmpty);
    expect(find.byKey(const ValueKey('row-reply-1')), findsOneWidget);
  });

  testWidgets('a stale answer shows the changed question message', (
    tester,
  ) async {
    final api = FakeMachineApi()
      ..commandError = RemoteCommandException('stale');
    final h = harness([askedPane('a', menu: menuJson('s1'))], api: api);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('row-reply-1')));
    await tester.pump();
    await settle(tester);
    expect(
      find.text('The question changed, open the pane to see it'),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('row-reply-1')), findsOneWidget);
  });

  testWidgets('offline disables the buttons', (tester) async {
    final h = harness([askedPane('a', menu: menuJson('s1'))], ready: false);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    await tester.tap(find.byKey(const ValueKey('row-reply-1')));
    await tester.pump();
    expect(find.text('Picked Yes'), findsNothing);
    expect(menuCommands(h), isEmpty);
  });

  testWidgets('a long menu shows Reply and opens the chat instead', (
    tester,
  ) async {
    final h = harness([
      askedPane(
        'a',
        menu: menuJson(
          's1',
          items: [
            for (var i = 1; i <= 4; i++) {'index': i, 'label': 'Option $i'},
          ],
        ),
      ),
    ]);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.byKey(const ValueKey('row-reply-1')), findsNothing);
    expect(find.byKey(const ValueKey('row-reply-open')), findsOneWidget);
  });

  testWidgets('free text waits and rows that are not waiting have no buttons', (
    tester,
  ) async {
    final h = harness([
      askedPane('a'),
      askedPane('b', menu: menuJson('s9'), rail: 'idle'),
    ]);
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.byKey(const ValueKey('row-reply-open')), findsNothing);
    expect(find.byKey(const ValueKey('row-reply-1')), findsNothing);
  });
}
