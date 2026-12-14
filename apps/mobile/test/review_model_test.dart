import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/viewers/diff_model.dart';
import 'package:orrery_remote/ui/viewers/review_model.dart';

const String sample = '''diff --git a/a.dart b/a.dart
--- a/a.dart
+++ b/a.dart
@@ -10,3 +20,3 @@
 keep
-gone
+added
''';

ReviewComment c(String path, int no, String text, {bool old = false}) =>
    ReviewComment(path: path, old: old, no: no, code: 'code $no', text: text);

void main() {
  test('lineRef maps diff lines to new and old numbers', () {
    final lines = parseDiff(sample);
    expect(lineRef(lines[0]), isNull);
    expect(lineRef(lines[1])!.key, 'n20');
    final del = lineRef(lines[2])!;
    expect(del.old, isTrue);
    expect(del.no, 11);
    expect(lineRef(lines[3])!.key, 'n21');
  });

  test('large hunk folds above 80 lines and opens by start index', () {
    final b = StringBuffer('@@ -1,90 +1,90 @@\n');
    for (var i = 0; i < 81; i++) {
      b.writeln('+line $i');
    }
    b.writeln('@@ -200,2 +200,2 @@');
    b.writeln('+tail');
    final lines = parseDiff(b.toString());
    final rows = rowsFor(lines, {}, {});
    expect(rows[0], isA<LineRow>());
    final fold = rows[1] as HunkFoldRow;
    expect(fold.count, 81);
    expect(rows.length, 4);
    final open = rowsFor(lines, {}, {fold.start});
    expect(open.whereType<HunkFoldRow>(), isEmpty);
    expect(open.length, 1 + 81 + 2);
  });

  test('hunk of exactly 80 lines stays open', () {
    final b = StringBuffer('@@ -1,80 +1,80 @@\n');
    for (var i = 0; i < 80; i++) {
      b.writeln('+l$i');
    }
    final rows = rowsFor(parseDiff(b.toString()), {}, {});
    expect(rows.whereType<HunkFoldRow>(), isEmpty);
    expect(rows.length, 81);
  });

  test('context fold keeps absolute index across hunks', () {
    final b = StringBuffer('@@ -1,2 +1,2 @@\n+a\n@@ -50,40 +50,40 @@\n');
    for (var i = 0; i < 30; i++) {
      b.writeln(' ctx $i');
    }
    b.writeln('+z');
    final lines = parseDiff(b.toString());
    final rows = rowsFor(lines, {}, {});
    final fold = rows.whereType<FoldRow>().single;
    expect(fold.start, greaterThan(2));
    final open = rowsFor(lines, {fold.start}, {});
    expect(open.whereType<FoldRow>(), isEmpty);
  });

  test('prompt lists file:line, code and comment sorted', () {
    final out = buildReviewPrompt([
      c('b.dart', 3, 'later'),
      c('a.dart', 9, 'second'),
      c('a.dart', 2, 'first'),
      c('a.dart', 5, 'was removed', old: true),
    ], head: 'Fix these:');
    expect(
      out.text,
      'Fix these:\n\na.dart:2\n> code 2\nfirst\n\na.dart:9\n> code 9\nsecond'
      '\n\na.dart:5 (old)\n> code 5\nwas removed\n\nb.dart:3\n> code 3\nlater',
    );
    expect(out.included.length, 4);
    expect(out.left, 0);
  });

  test('prompt stops at the limit and reports what is left', () {
    final comments = [for (var i = 1; i <= 10; i++) c('a.dart', i, 'x' * 100)];
    final out = buildReviewPrompt(comments, head: 'H', limit: 400);
    expect(out.text.length, lessThanOrEqualTo(400));
    expect(out.included.length + out.left, 10);
    expect(out.left, greaterThan(0));
    expect(out.included.first, 'a.dart|n1');
  });

  test('draft put replaces same line, empty text removes', () {
    var d = const ReviewDraft();
    d = d.put(c('a.dart', 1, 'one'));
    d = d.put(c('a.dart', 1, 'uno'));
    expect(d.count, 1);
    expect(d.at('a.dart', const LineRef(false, 1))!.text, 'uno');
    d = d.put(c('a.dart', 1, '  '));
    expect(d.count, 0);
  });

  test('draft clips long comment and code', () {
    final d = const ReviewDraft().put(
      ReviewComment(
        path: 'a',
        old: false,
        no: 1,
        code: 'y' * 500,
        text: 'x' * 900,
      ),
    );
    final only = d.comments.values.single;
    expect(only.text.length, reviewCommentMax);
    expect(only.code.length, lessThanOrEqualTo(reviewCodeMax + 3));
  });

  test('encode and decode round trip, bad data is empty', () {
    final d = const ReviewDraft()
        .put(c('a.dart', 1, 'one'))
        .put(c('a.dart', 4, 'del', old: true))
        .toggleReviewed('a.dart');
    final back = ReviewDraft.decode(d.encode());
    expect(back.count, 2);
    expect(back.reviewed, {'a.dart'});
    expect(back.loaded, isTrue);
    expect(ReviewDraft.decode('not json').count, 0);
    expect(ReviewDraft.decode('{"v":99,"comments":[]}').count, 0);
    expect(ReviewDraft.decode(null).loaded, isTrue);
  });

  test('withoutIds drops sent comments and reviewed marks only', () {
    var d = const ReviewDraft()
        .put(c('a.dart', 1, 'one'))
        .put(c('a.dart', 2, 'two'))
        .toggleReviewed('a.dart');
    d = d.withoutIds(['a.dart|n1']);
    expect(d.count, 1);
    expect(d.at('a.dart', const LineRef(false, 2)), isNotNull);
    expect(d.reviewed, isEmpty);
  });

  test('key carries machine, project and version', () {
    expect(reviewKey('m1', '/r'), 'review.draft.v1.m1|/r');
  });
}
