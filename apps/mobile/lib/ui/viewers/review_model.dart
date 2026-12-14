import 'dart:convert';

import 'diff_model.dart';

const int reviewVersion = 1;
const int reviewCommentMax = 300;
const int reviewCodeMax = 120;
const int reviewPromptMax = 2000;

String reviewKey(String machineId, String root) =>
    'review.draft.v$reviewVersion.$machineId|$root';

class ReviewComment {
  const ReviewComment({
    required this.path,
    required this.old,
    required this.no,
    required this.code,
    required this.text,
  });

  final String path;
  final bool old;
  final int no;
  final String code;
  final String text;

  String get id => commentId(path, LineRef(old, no));

  String get ref => old ? '$path:$no (old)' : '$path:$no';

  Map<String, Object?> toJson() => {
    'p': path,
    'o': old,
    'n': no,
    'c': code,
    't': text,
  };

  static ReviewComment? fromJson(Object? raw) {
    if (raw is! Map) return null;
    final path = raw['p'];
    final old = raw['o'];
    final no = raw['n'];
    final code = raw['c'];
    final text = raw['t'];
    if (path is! String ||
        old is! bool ||
        no is! int ||
        code is! String ||
        text is! String ||
        text.trim().isEmpty) {
      return null;
    }
    return ReviewComment(path: path, old: old, no: no, code: code, text: text);
  }
}

String commentId(String path, LineRef ref) => '$path|${ref.key}';

String clipCode(String code) {
  final one = code.trimRight();
  return one.length <= reviewCodeMax
      ? one
      : '${one.substring(0, reviewCodeMax)}...';
}

class ReviewDraft {
  const ReviewDraft({
    this.comments = const {},
    this.reviewed = const {},
    this.loaded = false,
  });

  final Map<String, ReviewComment> comments;
  final Set<String> reviewed;
  final bool loaded;

  int get count => comments.length;

  bool get isEmpty => comments.isEmpty && reviewed.isEmpty;

  ReviewComment? at(String path, LineRef ref) => comments[commentId(path, ref)];

  Set<String> keysFor(String path) => {
    for (final c in comments.values)
      if (c.path == path) LineRef(c.old, c.no).key,
  };

  ReviewDraft put(ReviewComment comment) {
    final text = comment.text.trim();
    if (text.isEmpty) {
      return remove(comment.path, LineRef(comment.old, comment.no));
    }
    final clipped = text.length > reviewCommentMax
        ? text.substring(0, reviewCommentMax)
        : text;
    return ReviewDraft(
      comments: {
        ...comments,
        comment.id: ReviewComment(
          path: comment.path,
          old: comment.old,
          no: comment.no,
          code: clipCode(comment.code),
          text: clipped,
        ),
      },
      reviewed: reviewed,
      loaded: loaded,
    );
  }

  ReviewDraft remove(String path, LineRef ref) {
    final id = commentId(path, ref);
    if (!comments.containsKey(id)) return this;
    return ReviewDraft(
      comments: {...comments}..remove(id),
      reviewed: reviewed,
      loaded: loaded,
    );
  }

  ReviewDraft withoutIds(Iterable<String> ids) {
    final drop = ids.toSet();
    return ReviewDraft(
      comments: {
        for (final e in comments.entries)
          if (!drop.contains(e.key)) e.key: e.value,
      },
      reviewed: const {},
      loaded: loaded,
    );
  }

  ReviewDraft toggleReviewed(String path) => ReviewDraft(
    comments: comments,
    reviewed: reviewed.contains(path)
        ? ({...reviewed}..remove(path))
        : {...reviewed, path},
    loaded: loaded,
  );

  ReviewDraft markLoaded() =>
      ReviewDraft(comments: comments, reviewed: reviewed, loaded: true);

  String encode() => jsonEncode({
    'v': reviewVersion,
    'comments': [for (final c in comments.values) c.toJson()],
    'reviewed': reviewed.toList(),
  });

  static ReviewDraft decode(String? raw) {
    if (raw == null) return const ReviewDraft(loaded: true);
    try {
      final map = jsonDecode(raw);
      if (map is! Map || map['v'] != reviewVersion) {
        return const ReviewDraft(loaded: true);
      }
      final list = map['comments'];
      final seen = map['reviewed'];
      final found = [
        if (list is List)
          for (final e in list) ?ReviewComment.fromJson(e),
      ];
      return ReviewDraft(
        comments: {for (final c in found) c.id: c},
        reviewed: {if (seen is List) ...seen.whereType<String>()},
        loaded: true,
      );
    } on FormatException {
      return const ReviewDraft(loaded: true);
    }
  }
}

class ReviewPrompt {
  const ReviewPrompt(this.text, this.included, this.left);

  final String text;
  final List<String> included;
  final int left;
}

ReviewPrompt buildReviewPrompt(
  Iterable<ReviewComment> comments, {
  required String head,
  int limit = reviewPromptMax,
}) {
  final sorted = comments.toList()
    ..sort((a, b) {
      final byPath = a.path.compareTo(b.path);
      if (byPath != 0) return byPath;
      if (a.old != b.old) return a.old ? 1 : -1;
      return a.no.compareTo(b.no);
    });
  final buffer = StringBuffer(head);
  final included = <String>[];
  for (final c in sorted) {
    final block = StringBuffer('\n\n${c.ref}');
    if (c.code.trim().isNotEmpty) block.write('\n> ${c.code}');
    block.write('\n${c.text}');
    if (buffer.length + block.length > limit && included.isNotEmpty) break;
    buffer.write(block);
    included.add(c.id);
  }
  return ReviewPrompt(
    buffer.toString(),
    included,
    sorted.length - included.length,
  );
}
