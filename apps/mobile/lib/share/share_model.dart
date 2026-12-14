import 'dart:convert';
import 'dart:typed_data';

import '../media/image_prep.dart';

const int maxShareTextBytes = 32 * 1024;
const int maxShareFileBytes = 1024 * 1024;
const int maxShareRawTextBytes = 2 * 1024 * 1024;
const String secretMask = '[removed]';

enum ShareKind { text, url, image, file }

enum ShareIssue { empty, tooLarge, unsupported }

class SharedContent {
  const SharedContent({
    required this.kind,
    this.text = '',
    this.name,
    this.bytes,
    this.subject,
  });

  final ShareKind kind;
  final String text;
  final String? name;
  final Uint8List? bytes;
  final String? subject;
}

class ShareParse {
  const ShareParse.ok(SharedContent this.content) : issue = null;
  const ShareParse.fail(ShareIssue this.issue) : content = null;

  final SharedContent? content;
  final ShareIssue? issue;
}

class SecretHit {
  const SecretHit(this.start, this.end);

  final int start;
  final int end;
}

final List<RegExp> _secretPatterns = [
  RegExp(
    r'-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?(?:-----END [A-Z ]*PRIVATE KEY-----|$)',
  ),
  RegExp(r'\bAKIA[0-9A-Z]{16}\b'),
  RegExp(r'\bgh[pousr]_[A-Za-z0-9]{30,}'),
  RegExp(r'\bgithub_pat_[A-Za-z0-9_]{40,}'),
  RegExp(r'\bsk-[A-Za-z0-9_-]{20,}'),
  RegExp(r'\bxox[baprs]-[A-Za-z0-9-]{10,}'),
  RegExp(r'\bAIza[0-9A-Za-z_-]{35}'),
  RegExp(r'\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}'),
  RegExp(r'\bBearer\s+[A-Za-z0-9._~+/=-]{20,}'),
];

final RegExp _assignment = RegExp(
  r'''(?:password|passwd|pwd|secret|token|api[_-]?key|access[_-]?key|auth)\w*["']?\s*[:=]\s*["']?([^\s"']{6,})''',
  caseSensitive: false,
);

List<SecretHit> findSecrets(String text) {
  if (text.isEmpty) return const [];
  final hits = <SecretHit>[];
  for (final pattern in _secretPatterns) {
    for (final m in pattern.allMatches(text)) {
      hits.add(SecretHit(m.start, m.end));
    }
  }
  for (final m in _assignment.allMatches(text)) {
    final value = m.group(1)!;
    hits.add(SecretHit(m.end - value.length, m.end));
  }
  hits.sort((a, b) => a.start.compareTo(b.start));
  final merged = <SecretHit>[];
  for (final hit in hits) {
    if (merged.isNotEmpty && hit.start <= merged.last.end) {
      final last = merged.removeLast();
      merged.add(
        SecretHit(last.start, hit.end > last.end ? hit.end : last.end),
      );
    } else {
      merged.add(hit);
    }
  }
  return merged;
}

String maskSecrets(String text, List<SecretHit> hits) {
  if (hits.isEmpty) return text;
  final out = StringBuffer();
  var at = 0;
  for (final hit in hits) {
    out
      ..write(text.substring(at, hit.start))
      ..write(secretMask);
    at = hit.end;
  }
  out.write(text.substring(at));
  return out.toString();
}

class FittedText {
  const FittedText(this.text, this.truncated);

  final String text;
  final bool truncated;
}

FittedText fitText(
  String text, {
  int maxBytes = maxShareTextBytes,
  bool keepTail = false,
}) {
  final raw = utf8.encode(text);
  if (raw.length <= maxBytes) return FittedText(text, false);
  final slice = keepTail
      ? raw.sublist(raw.length - maxBytes)
      : raw.sublist(0, maxBytes);
  final cut = utf8.decode(slice, allowMalformed: true).replaceAll('�', '');
  return FittedText(cut, true);
}

final RegExp _urlOnly = RegExp(r'^https?://\S+$', caseSensitive: false);

bool isSingleUrl(String text) => _urlOnly.hasMatch(text.trim());

ShareParse classifyShare(Map<Object?, Object?> raw) {
  final type = raw['type'];
  final error = raw['error'];
  if (error == 'tooLarge') return const ShareParse.fail(ShareIssue.tooLarge);
  if (error != null) return const ShareParse.fail(ShareIssue.unsupported);
  final name = raw['name'] is String ? raw['name'] as String : null;
  final subject = raw['subject'] is String
      ? (raw['subject'] as String).trim()
      : null;
  final data = raw['bytes'];
  final bytes = data is Uint8List ? data : null;
  switch (type) {
    case 'text':
      final text = raw['text'];
      if (text is! String || text.trim().isEmpty) {
        return const ShareParse.fail(ShareIssue.empty);
      }
      if (utf8.encode(text).length > maxShareRawTextBytes) {
        return const ShareParse.fail(ShareIssue.tooLarge);
      }
      final trimmed = text.trim();
      return ShareParse.ok(
        SharedContent(
          kind: isSingleUrl(trimmed) ? ShareKind.url : ShareKind.text,
          text: trimmed,
          subject: subject == null || subject.isEmpty ? null : subject,
        ),
      );
    case 'image':
      if (bytes == null || bytes.isEmpty) {
        return const ShareParse.fail(ShareIssue.empty);
      }
      if (bytes.length > maxImageBytes) {
        return const ShareParse.fail(ShareIssue.tooLarge);
      }
      if (imageKind(bytes) == null) {
        return const ShareParse.fail(ShareIssue.unsupported);
      }
      return ShareParse.ok(
        SharedContent(kind: ShareKind.image, bytes: bytes, name: name),
      );
    case 'file':
      if (bytes == null || bytes.isEmpty) {
        return const ShareParse.fail(ShareIssue.empty);
      }
      if (bytes.length > maxShareFileBytes) {
        return const ShareParse.fail(ShareIssue.tooLarge);
      }
      final text = utf8.decode(bytes, allowMalformed: true);
      if (text.contains('\u0000')) {
        return const ShareParse.fail(ShareIssue.unsupported);
      }
      if (text.trim().isEmpty) return const ShareParse.fail(ShareIssue.empty);
      return ShareParse.ok(
        SharedContent(kind: ShareKind.file, text: text, name: name),
      );
  }
  return const ShareParse.fail(ShareIssue.unsupported);
}

class SharePlan {
  const SharePlan({
    required this.text,
    required this.truncated,
    required this.secrets,
  });

  final String text;
  final bool truncated;
  final int secrets;
}

SharePlan planShare(SharedContent content, {required bool dropSecrets}) {
  if (content.kind == ShareKind.image) {
    return const SharePlan(text: '', truncated: false, secrets: 0);
  }
  final fitted = fitText(
    content.text,
    keepTail: content.kind == ShareKind.file,
  );
  final hits = findSecrets(fitted.text);
  final body = dropSecrets ? maskSecrets(fitted.text, hits) : fitted.text;
  return SharePlan(
    text: composeShareText(content, body),
    truncated: fitted.truncated,
    secrets: hits.length,
  );
}

String composeShareText(SharedContent content, String body) {
  switch (content.kind) {
    case ShareKind.url:
      final subject = content.subject;
      if (subject != null && subject.isNotEmpty && subject != body) {
        return '$subject\n$body';
      }
      return body;
    case ShareKind.file:
      final name = content.name;
      final head = name == null || name.isEmpty ? '' : '$name\n';
      final fence = body.contains('```') ? '````' : '```';
      return '$head$fence\n${body.trimRight()}\n$fence';
    case ShareKind.text:
    case ShareKind.image:
      return body;
  }
}
