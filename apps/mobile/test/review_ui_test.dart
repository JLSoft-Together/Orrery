import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/chat/chat_screen.dart';
import 'package:orrery_remote/ui/run/crash_draft.dart';
import 'package:orrery_remote/ui/viewers/changes_page.dart';
import 'package:orrery_remote/ui/viewers/review_model.dart';
import 'package:orrery_remote/ui/viewers/review_state.dart';

import 'support/ui_fakes.dart';

const String root = 'C:\\work\\alpha';

JsonMap ok(Object? data) => {'re': 'x', 'ok': true, 'data': data};

Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 150));
  }
}

String diffFor(String name) =>
    '''diff --git a/$name b/$name
--- a/$name
+++ b/$name
@@ -1,2 +1,3 @@
 keep $name
-gone $name
+added $name
''';

Map<String, dynamic> entry(String path) => {
  'path': path,
  'x': '.',
  'y': 'M',
  'kind': 'modified',
  'staged': false,
  'added': 1,
  'removed': 1,
};

Harness build(MemorySecureKv kv, {bool chat = true}) {
  final h = Harness(
    api: FakeMachineApi(),
    viewState: view(
      ws: workspace([
        tab('t1', [
          {...pane('a', title: 'refactor'), 'cwd': root},
        ], project: root),
      ]),
      snapshot: dashboard(),
      hello: chat ? {'chat': 1} : const {},
    ),
    linkState: linkReady,
    extraOverrides: [reviewKvProvider.overrideWithValue(kv)],
  );
  h.api.responder = (type, fields) {
    if (type == 'git.status') {
      return ok({
        'ok': true,
        'root': root,
        'branch': 'main',
        'ahead': 0,
        'behind': 0,
        'entries': [entry('a.dart'), entry('b.dart')],
        'truncated': false,
      });
    }
    if (type == 'git.diff') {
      return ok({'ok': true, 'text': diffFor(fields!['path'] as String)});
    }
    return ok(null);
  };
  return h;
}

Future<void> openPager(Harness h, WidgetTester tester) async {
  await h.pump(tester, const ChangesPage(machineId: 'm1', root: root));
  await settle(tester);
  await tester.tap(find.text('a.dart'));
  await settle(tester);
}

Future<void> comment(WidgetTester tester, String key, String text) async {
  await tester.tap(find.byKey(ValueKey(key)));
  await settle(tester);
  await tester.enterText(find.byKey(const ValueKey('review-input')), text);
  await tester.pump();
  await tester.tap(find.byKey(const ValueKey('review-save')));
  await settle(tester);
}

void main() {
  testWidgets('tap a line, comment, count shows in the bar and persists', (
    tester,
  ) async {
    final kv = MemorySecureKv();
    final h = build(kv);
    await openPager(h, tester);
    expect(find.byKey(const ValueKey('review-count')), findsNothing);
    await comment(tester, 'diff-line-n2', 'rename this');
    expect(find.text('1 comment'), findsOneWidget);
    expect(find.text('rename this'), findsOneWidget);
    expect(find.byKey(const ValueKey('review-mark-n2')), findsOneWidget);
    expect(kv.data.keys.single, 'review.draft.v1.m1|$root');
    expect(ReviewDraft.decode(kv.data.values.single).count, 1);
  });

  testWidgets('old side line is commented with its old number', (tester) async {
    final kv = MemorySecureKv();
    final h = build(kv);
    await openPager(h, tester);
    await comment(tester, 'diff-line-o2', 'why removed');
    final saved = ReviewDraft.decode(kv.data.values.single).comments.values;
    expect(saved.single.old, isTrue);
    expect(saved.single.no, 2);
    expect(saved.single.path, 'a.dart');
  });

  testWidgets('swipe moves to next file and mark reviewed sticks', (
    tester,
  ) async {
    final kv = MemorySecureKv();
    final h = build(kv);
    await openPager(h, tester);
    expect(find.text('1 of 2'), findsOneWidget);
    await tester.drag(
      find.byKey(const ValueKey('review-pages')),
      const Offset(-500, 0),
    );
    await settle(tester);
    expect(find.text('2 of 2'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('review-seen')));
    await settle(tester);
    expect(ReviewDraft.decode(kv.data.values.single).reviewed, {'b.dart'});
    await tester.pageBack();
    await settle(tester);
    expect(find.byKey(const ValueKey('seen-b.dart')), findsOneWidget);
    expect(find.byKey(const ValueKey('seen-a.dart')), findsNothing);
  });

  testWidgets('remove deletes the comment and the stored draft', (
    tester,
  ) async {
    final kv = MemorySecureKv();
    final h = build(kv);
    await openPager(h, tester);
    await comment(tester, 'diff-line-n2', 'temp');
    await tester.tap(find.byKey(const ValueKey('diff-line-n2')));
    await settle(tester);
    await tester.tap(find.byKey(const ValueKey('review-remove')));
    await settle(tester);
    expect(find.byKey(const ValueKey('review-count')), findsNothing);
    expect(kv.data, isEmpty);
  });

  testWidgets('send fills the agent composer, sends nothing, clears draft', (
    tester,
  ) async {
    final kv = MemorySecureKv();
    final h = build(kv);
    await openPager(h, tester);
    await comment(tester, 'diff-line-n2', 'rename this');
    await tester.tap(find.byKey(const ValueKey('review-send')));
    await settle(tester);
    expect(find.byType(ChatScreen), findsOneWidget);
    final input = tester.widget<TextField>(
      find.byKey(const ValueKey('chat-input')),
    );
    expect(input.controller!.text, contains('a.dart:2'));
    expect(input.controller!.text, contains('> added a.dart'));
    expect(input.controller!.text, contains('rename this'));
    expect(h.api.inputs, isEmpty);
    expect(h.api.commands.any((c) => c.$1 == 'chat.send'), isFalse);
    expect(h.container.read(crashDraftProvider), isEmpty);
    expect(h.container.read(reviewProvider(('m1', root))).count, 0);
    expect(kv.data, isEmpty);
    expect(find.textContaining('Not sent yet'), findsOneWidget);
  });

  testWidgets('machine without chat keeps the draft and says why', (
    tester,
  ) async {
    final kv = MemorySecureKv();
    final h = build(kv, chat: false);
    await openPager(h, tester);
    await comment(tester, 'diff-line-n2', 'keep me');
    await tester.tap(find.byKey(const ValueKey('review-send')));
    await settle(tester);
    expect(find.byType(ChatScreen), findsNothing);
    expect(find.textContaining('no chat view'), findsOneWidget);
    expect(h.container.read(reviewProvider(('m1', root))).count, 1);
    expect(h.container.read(crashDraftProvider), isEmpty);
  });

  testWidgets('saved draft loads on open', (tester) async {
    final kv = MemorySecureKv();
    kv.data['review.draft.v1.m1|$root'] = const ReviewDraft()
        .put(
          const ReviewComment(
            path: 'a.dart',
            old: false,
            no: 2,
            code: 'added a.dart',
            text: 'from before',
          ),
        )
        .encode();
    final h = build(kv);
    await openPager(h, tester);
    expect(find.text('1 comment'), findsOneWidget);
    expect(find.text('from before'), findsOneWidget);
  });
}
