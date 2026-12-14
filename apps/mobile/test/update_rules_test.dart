import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/update/update_rules.dart';

Map<String, Object?> asset(
  String name, {
  int size = 1000,
  String? digest,
  String? url,
}) => {
  'name': name,
  'size': size,
  'browser_download_url':
      url ??
      'https://github.com/JLSoft-Together/Orrery/releases/download/v4.2.0/$name',
  'digest': ?digest,
};

final String hex = 'a' * 64;

Map<String, Object?> release({
  String tag = 'v4.2.0',
  bool draft = false,
  bool pre = false,
  List<Object?>? assets,
  String body = 'notes',
}) => {
  'tag_name': tag,
  'draft': draft,
  'prerelease': pre,
  'body': body,
  'html_url': 'https://github.com/JLSoft-Together/Orrery/releases/tag/$tag',
  'assets':
      assets ??
      [
        asset('Orrery-Setup-4.2.0.exe', digest: 'sha256:$hex'),
        asset('Orrery-Remote-4.2.0.apk', size: 4096, digest: 'sha256:$hex'),
      ],
};

void main() {
  test('semver compare', () {
    expect(isNewerVersion('4.10.0', '4.9.0'), isTrue);
    expect(isNewerVersion('4.1.1', '4.1.1'), isFalse);
    expect(isNewerVersion('v4.2.0', '4.1.9'), isTrue);
    expect(isNewerVersion('4.1.0', '4.1.1'), isFalse);
    expect(isNewerVersion('4.2.0-beta.1', '4.1.9'), isTrue);
    expect(isNewerVersion('garbage', '4.0.0'), isFalse);
    expect(isNewerVersion('4.2.0', ''), isFalse);
    expect(compareVersions('1.0', '1.0.0'), 0);
    expect(cleanVersion('v3.1'), '3.1.0');
    expect(cleanVersion('2.5.0+abc'), '2.5.0');
    expect(parseSemver('latest'), isNull);
  });

  test('digest parsing', () {
    expect(parseDigest('sha256:$hex'), hex);
    expect(parseDigest('SHA256:${hex.toUpperCase()}'), isNull);
    expect(parseDigest('sha256:${'B' * 64}'), 'b' * 64);
    expect(parseDigest('sha256:abc'), isNull);
    expect(parseDigest('md5:$hex'), isNull);
    expect(parseDigest(null), isNull);
    expect(parseDigest(5), isNull);
  });

  test('download host allow list', () {
    expect(isAllowedDownload('https://github.com/a/b/x.apk'), isTrue);
    expect(
      isAllowedDownload('https://objects.githubusercontent.com/x'),
      isTrue,
    );
    expect(isAllowedDownload('http://github.com/x'), isFalse);
    expect(isAllowedDownload('https://evil.example/x.apk'), isFalse);
    expect(isAllowedDownload('https://u:p@github.com/x'), isFalse);
    expect(
      isAllowedDownload('https://githubusercontent.com.evil.io/x'),
      isFalse,
    );
  });

  test('parseRelease picks the apk and its digest', () {
    final r = parseRelease(release())!;
    expect(r.version, '4.2.0');
    expect(r.apk!.name, 'Orrery-Remote-4.2.0.apk');
    expect(r.apk!.size, 4096);
    expect(r.apk!.sha256, hex);
    expect(r.apk!.installable, isTrue);
    expect(r.notes, 'notes');
  });

  test('draft, prerelease and bad tag are ignored', () {
    expect(parseRelease(release(draft: true)), isNull);
    expect(parseRelease(release(pre: true)), isNull);
    expect(parseRelease(release(tag: 'nightly')), isNull);
    expect(parseRelease('x'), isNull);
    expect(parseRelease(null), isNull);
  });

  test('missing apk or digest', () {
    final none = parseRelease(
      release(assets: [asset('Orrery-Setup-4.2.0.exe', digest: 'sha256:$hex')]),
    )!;
    expect(none.apk, isNull);
    final noDigest = parseRelease(
      release(assets: [asset('Orrery-Remote-4.2.0.apk')]),
    )!;
    expect(noDigest.apk!.installable, isFalse);
  });

  test('apk with foreign host or zero size is skipped', () {
    final r = parseRelease(
      release(
        assets: [
          asset(
            'Orrery-Remote-4.2.0.apk',
            url: 'https://evil.example/a.apk',
            digest: 'sha256:$hex',
          ),
          asset('Orrery-Remote-4.2.0.apk', size: 0, digest: 'sha256:$hex'),
        ],
      ),
    )!;
    expect(r.apk, isNull);
  });

  test('exact name wins over a loose match', () {
    final r = parseRelease(
      release(
        assets: [
          asset('Orrery-Remote-old.apk', size: 1, digest: 'sha256:$hex'),
          asset('Orrery-Remote-4.2.0.apk', size: 2, digest: 'sha256:$hex'),
        ],
      ),
    )!;
    expect(r.apk!.size, 2);
  });

  test('foreign html_url falls back to the releases page', () {
    final json = release()..['html_url'] = 'https://evil.example/x';
    expect(parseRelease(json)!.page.toString(), updatePageUrl);
  });

  test('shortNotes trims headings, blanks and length', () {
    expect(
      shortNotes('## Có gì mới\n\n- **Sửa** lỗi\n\n`x`'),
      'Có gì mới\n- Sửa lỗi\nx',
    );
    final many = List.generate(20, (i) => 'line $i').join('\n');
    expect(shortNotes(many).split('\n'), hasLength(updateNotesMaxLines));
    final long = shortNotes('a' * 2000);
    expect(long.length, updateNotesMaxChars + 3);
    expect(long.endsWith('...'), isTrue);
  });

  test('effective version and mark settling', () {
    expect(effectiveVersion('4.0.11', '4.1.1'), '4.1.1');
    expect(effectiveVersion('4.2.0', '4.1.1'), '4.2.0');
    expect(effectiveVersion('4.0.11', null), '4.0.11');
    final now = DateTime(2026, 12, 15, 12);
    final at = now.millisecondsSinceEpoch;
    final pending = InstallMark(version: '4.1.1', sha256: hex, at: at);
    final done = settleMarks(
      installed: null,
      pending: pending,
      updateTime: now.add(const Duration(minutes: 1)),
      now: now.add(const Duration(minutes: 2)),
    );
    expect(done.installed!.version, '4.1.1');
    expect(done.pending, isNull);
    final waiting = settleMarks(
      installed: null,
      pending: pending,
      updateTime: now.subtract(const Duration(days: 9)),
      now: now.add(const Duration(minutes: 2)),
    );
    expect(waiting.installed, isNull);
    expect(waiting.pending, isNotNull);
    final stale = settleMarks(
      installed: null,
      pending: pending,
      updateTime: null,
      now: now.add(const Duration(days: 2)),
    );
    expect(stale.pending, isNull);
    expect(InstallMark.decode(pending.encode())!.sha256, hex);
    expect(InstallMark.decode('{bad'), isNull);
  });

  test('release json round trip and tamper checks', () {
    final r = parseRelease(release())!;
    final back = releaseFromJson(releaseToJsonString(r))!;
    expect(back.version, '4.2.0');
    expect(back.apk!.sha256, hex);
    expect(back.apk!.url, r.apk!.url);
    expect(releaseFromJson('nope'), isNull);
    expect(releaseFromJson(null), isNull);
    final evil = releaseToJson(r);
    (evil['apk']! as Map<String, Object?>)['url'] =
        'https://evil.example/a.apk';
    expect(releaseFromJson(jsonEncode(evil))!.apk, isNull);
  });

  test('check cadence', () {
    final now = DateTime(2026, 12, 15, 12);
    expect(shouldCheck(now: now, last: null), isTrue);
    expect(
      shouldCheck(now: now, last: now.subtract(const Duration(hours: 11))),
      isFalse,
    );
    expect(
      shouldCheck(now: now, last: now.subtract(const Duration(hours: 12))),
      isTrue,
    );
    expect(
      shouldCheck(now: now, last: now.add(const Duration(hours: 1))),
      isTrue,
    );
    expect(parseCheckStamp('abc'), isNull);
    expect(parseCheckStamp(null), isNull);
    expect(parseCheckStamp('1000')!.millisecondsSinceEpoch, 1000);
    expect(updateCheckKey('4.0.11'), 'update.lastCheck.v1.4.0.11');
  });
}
