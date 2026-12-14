import 'dart:convert';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/media/image_prep.dart';
import 'package:orrery_remote/share/share_model.dart';
import 'package:orrery_remote/share/share_source.dart';

Uint8List pngBytes([int extra = 0]) => Uint8List.fromList([
  0x89,
  0x50,
  0x4E,
  0x47,
  0x0D,
  0x0A,
  0x1A,
  0x0A,
  ...List.filled(16 + extra, 0),
]);

void main() {
  group('classify', () {
    test('plain text stays text and is trimmed', () {
      final r = classifyShare({'type': 'text', 'text': '  hello\n'});
      expect(r.content!.kind, ShareKind.text);
      expect(r.content!.text, 'hello');
    });

    test('a single link is a url and keeps the subject', () {
      final r = classifyShare({
        'type': 'text',
        'text': 'https://example.com/a?b=1',
        'subject': 'Example',
      });
      expect(r.content!.kind, ShareKind.url);
      expect(r.content!.subject, 'Example');
    });

    test('text with a link and words is text', () {
      final r = classifyShare({
        'type': 'text',
        'text': 'see https://example.com',
      });
      expect(r.content!.kind, ShareKind.text);
    });

    test('empty and blank text fail', () {
      expect(
        classifyShare({'type': 'text', 'text': '  '}).issue,
        ShareIssue.empty,
      );
      expect(classifyShare({'type': 'text'}).issue, ShareIssue.empty);
    });

    test('native errors map to issues', () {
      expect(classifyShare({'error': 'tooLarge'}).issue, ShareIssue.tooLarge);
      expect(
        classifyShare({'error': 'unsupported'}).issue,
        ShareIssue.unsupported,
      );
      expect(classifyShare({'error': 'failed'}).issue, ShareIssue.unsupported);
    });

    test('image must be a known format and under the cap', () {
      final ok = classifyShare({'type': 'image', 'bytes': pngBytes()});
      expect(ok.content!.kind, ShareKind.image);
      expect(
        classifyShare({
          'type': 'image',
          'bytes': Uint8List.fromList([1, 2, 3, 4]),
        }).issue,
        ShareIssue.unsupported,
      );
      expect(
        classifyShare({'type': 'image', 'bytes': Uint8List(maxImageBytes + 1)})
            .issue,
        ShareIssue.tooLarge,
      );
      expect(classifyShare({'type': 'image'}).issue, ShareIssue.empty);
    });

    test('log file decodes, binary and oversize are rejected', () {
      final ok = classifyShare({
        'type': 'file',
        'name': 'a.log',
        'bytes': Uint8List.fromList(utf8.encode('line one\nline two')),
      });
      expect(ok.content!.kind, ShareKind.file);
      expect(ok.content!.text, 'line one\nline two');
      expect(
        classifyShare({
          'type': 'file',
          'bytes': Uint8List.fromList([65, 0, 66]),
        }).issue,
        ShareIssue.unsupported,
      );
      expect(
        classifyShare({
          'type': 'file',
          'bytes': Uint8List(maxShareFileBytes + 1),
        }).issue,
        ShareIssue.tooLarge,
      );
    });

    test('unknown type is unsupported', () {
      expect(classifyShare({'type': 'zip'}).issue, ShareIssue.unsupported);
    });
  });

  group('secrets', () {
    test('finds well known tokens', () {
      const samples = [
        'AKIAABCDEFGHIJKLMNOP',
        'ghp_abcdefghijklmnopqrstuvwxyz0123456789',
        'sk-abcdefghijklmnopqrstuvwx',
        'xoxb-1234567890-abcdefghij',
        'eyJhbGciOiJIUzI1.eyJzdWIiOiIxMjM0.abcdEFGHijkl123',
        'Authorization: Bearer abcdefghijklmnopqrstuvwxyz1234',
        '-----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY-----',
      ];
      for (final s in samples) {
        expect(findSecrets('x $s y'), isNotEmpty, reason: s);
      }
    });

    test('finds assigned values and keeps the key name', () {
      const text = 'DB_PASSWORD=hunter2hunter\nname=bob';
      final hits = findSecrets(text);
      expect(hits, hasLength(1));
      expect(maskSecrets(text, hits), 'DB_PASSWORD=$secretMask\nname=bob');
    });

    test('plain prose has no hits', () {
      expect(findSecrets('Please fix the login screen layout.'), isEmpty);
      expect(findSecrets('https://example.com/docs'), isEmpty);
      expect(findSecrets(''), isEmpty);
    });

    test('overlapping hits merge into one', () {
      const text = 'token=Bearer abcdefghijklmnopqrstuvwxyz1234';
      final hits = findSecrets(text);
      expect(hits, hasLength(1));
      expect(maskSecrets(text, hits).contains('abcdefghij'), isFalse);
    });
  });

  group('fit and plan', () {
    test('short text is untouched', () {
      final f = fitText('abc');
      expect(f.truncated, isFalse);
      expect(f.text, 'abc');
    });

    test('long text is cut to the byte cap from the head or the tail', () {
      final text = '${'a' * 100}${'b' * 100}';
      final head = fitText(text, maxBytes: 100);
      expect(head.truncated, isTrue);
      expect(head.text, 'a' * 100);
      final tail = fitText(text, maxBytes: 100, keepTail: true);
      expect(tail.text, 'b' * 100);
    });

    test('cut never leaves a broken character', () {
      final f = fitText('é' * 100, maxBytes: 51);
      expect(f.truncated, isTrue);
      expect(f.text.contains('�'), isFalse);
      expect(utf8.encode(f.text).length, lessThanOrEqualTo(51));
    });

    test('plan counts secrets and masks only when asked', () {
      const content = SharedContent(
        kind: ShareKind.text,
        text: 'api_key=abcdef123456 ok',
      );
      final masked = planShare(content, dropSecrets: true);
      expect(masked.secrets, 1);
      expect(masked.text, 'api_key=$secretMask ok');
      final raw = planShare(content, dropSecrets: false);
      expect(raw.secrets, 1);
      expect(raw.text, 'api_key=abcdef123456 ok');
    });

    test('url with a different subject goes on two lines', () {
      const content = SharedContent(
        kind: ShareKind.url,
        text: 'https://e.com',
        subject: 'Title',
      );
      expect(
        planShare(content, dropSecrets: true).text,
        'Title\nhttps://e.com',
      );
    });

    test('file is fenced with its name and keeps the tail when cut', () {
      final text = '${'x' * maxShareTextBytes}END';
      final content = SharedContent(
        kind: ShareKind.file,
        name: 'run.log',
        text: text,
      );
      final plan = planShare(content, dropSecrets: true);
      expect(plan.truncated, isTrue);
      expect(plan.text.startsWith('run.log\n```\n'), isTrue);
      expect(plan.text.trimRight().endsWith('END\n```'), isTrue);
    });

    test('image plan has no text', () {
      final content = SharedContent(kind: ShareKind.image, bytes: pngBytes());
      expect(planShare(content, dropSecrets: true).text, isEmpty);
    });
  });

  group('channel source', () {
    TestWidgetsFlutterBinding.ensureInitialized();

    test('delivers the pending share on ready, then live ones', () async {
      const channel = MethodChannel('test/share');
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(channel, (call) async {
            if (call.method == 'ready') {
              return {'type': 'text', 'text': 'first'};
            }
            return null;
          });
      final source = ChannelShareSource(channel: channel);
      final got = <ShareParse>[];
      final sub = source.shares.listen(got.add);
      await Future<void>.delayed(const Duration(milliseconds: 20));
      expect(got.single.content!.text, 'first');
      await TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .handlePlatformMessage(
            'test/share',
            const StandardMethodCodec().encodeMethodCall(
              const MethodCall('share', {'type': 'text', 'text': 'second'}),
            ),
            (_) {},
          );
      await Future<void>.delayed(const Duration(milliseconds: 20));
      expect(got.last.content!.text, 'second');
      await sub.cancel();
    });
  });
}
