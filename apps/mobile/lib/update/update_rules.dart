import 'dart:convert';

const String updateRepo = 'JLSoft-Together/Orrery';
const String updateFeedUrl =
    'https://api.github.com/repos/$updateRepo/releases/latest';
const String updatePageUrl = 'https://github.com/$updateRepo/releases/latest';
const Duration updateEvery = Duration(hours: 12);
const int updateApkMaxBytes = 1 << 30;
const int updateNotesMaxChars = 600;
const int updateNotesMaxLines = 8;
const int updateFarFutureExp = 4102444800;

final RegExp _versionPattern = RegExp(
  r'^v?([0-9]{1,6})\.([0-9]{1,6})(?:\.([0-9]{1,6}))?(?:[-+].*)?$',
);
final RegExp _digestPattern = RegExp(r'^sha256:([0-9a-fA-F]{64})$');
final RegExp _apkName = RegExp(r'^Orrery-Remote-.+\.apk$');

List<int>? parseSemver(String raw) {
  final m = _versionPattern.firstMatch(raw.trim());
  if (m == null) return null;
  return [
    int.parse(m.group(1)!),
    int.parse(m.group(2)!),
    int.tryParse(m.group(3) ?? '0') ?? 0,
  ];
}

String? cleanVersion(String raw) => parseSemver(raw)?.join('.');

int compareVersions(String a, String b) {
  final x = parseSemver(a);
  final y = parseSemver(b);
  if (x == null || y == null) return 0;
  for (var i = 0; i < 3; i++) {
    if (x[i] != y[i]) return x[i] < y[i] ? -1 : 1;
  }
  return 0;
}

bool isNewerVersion(String latest, String current) =>
    parseSemver(latest) != null &&
    parseSemver(current) != null &&
    compareVersions(latest, current) > 0;

bool isAllowedDownload(String raw) {
  final uri = Uri.tryParse(raw);
  if (uri == null || uri.scheme != 'https' || uri.userInfo.isNotEmpty) {
    return false;
  }
  final host = uri.host;
  return host == 'github.com' || host.endsWith('.githubusercontent.com');
}

String? parseDigest(Object? raw) {
  if (raw is! String) return null;
  final m = _digestPattern.firstMatch(raw.trim());
  return m?.group(1)!.toLowerCase();
}

class ReleaseApk {
  const ReleaseApk({
    required this.name,
    required this.size,
    required this.url,
    required this.sha256,
  });

  final String name;
  final int size;
  final Uri url;
  final String? sha256;

  bool get installable => sha256 != null;
}

class ReleaseInfo {
  const ReleaseInfo({
    required this.version,
    required this.notes,
    required this.page,
    required this.apk,
  });

  final String version;
  final String notes;
  final Uri page;
  final ReleaseApk? apk;
}

String shortNotes(String body) {
  final lines = <String>[];
  for (final raw in body.split(RegExp(r'\r?\n'))) {
    final line = raw
        .replaceAll(RegExp(r'^\s{0,3}#{1,6}\s*'), '')
        .replaceAll('**', '')
        .replaceAll('`', '')
        .trim();
    if (line.isEmpty) continue;
    lines.add(line);
    if (lines.length == updateNotesMaxLines) break;
  }
  final text = lines.join('\n');
  final runes = text.runes.toList();
  return runes.length <= updateNotesMaxChars
      ? text
      : '${String.fromCharCodes(runes.take(updateNotesMaxChars)).trimRight()}...';
}

ReleaseApk? pickApk(Object? assets, String version) {
  if (assets is! List) return null;
  final exact = 'Orrery-Remote-$version.apk';
  ReleaseApk? loose;
  for (final raw in assets) {
    if (raw is! Map) continue;
    final name = raw['name'];
    final url = raw['browser_download_url'];
    final size = raw['size'];
    if (name is! String || url is! String || size is! int) continue;
    if (size < 1 || size > updateApkMaxBytes || !isAllowedDownload(url)) {
      continue;
    }
    if (!_apkName.hasMatch(name)) continue;
    final apk = ReleaseApk(
      name: name,
      size: size,
      url: Uri.parse(url),
      sha256: parseDigest(raw['digest']),
    );
    if (name == exact) return apk;
    loose ??= apk;
  }
  return loose;
}

ReleaseInfo? parseRelease(Object? json) {
  if (json is! Map) return null;
  if (json['draft'] == true || json['prerelease'] == true) return null;
  final tag = json['tag_name'];
  if (tag is! String) return null;
  final version = cleanVersion(tag);
  if (version == null) return null;
  final html = json['html_url'];
  final page = html is String && _isReleasePage(html)
      ? Uri.parse(html)
      : Uri.parse(updatePageUrl);
  final body = json['body'];
  return ReleaseInfo(
    version: version,
    notes: body is String ? shortNotes(body) : '',
    page: page,
    apk: pickApk(json['assets'], version),
  );
}

bool _isReleasePage(String raw) {
  final uri = Uri.tryParse(raw);
  return uri != null && uri.scheme == 'https' && uri.host == 'github.com';
}

String updateCheckKey(String currentVersion) =>
    'update.lastCheck.v1.$currentVersion';

bool shouldCheck({
  required DateTime now,
  required DateTime? last,
  Duration every = updateEvery,
}) {
  if (last == null) return true;
  final gap = now.difference(last);
  return gap.isNegative || gap >= every;
}

DateTime? parseCheckStamp(String? raw) {
  final ms = int.tryParse(raw ?? '');
  return ms == null ? null : DateTime.fromMillisecondsSinceEpoch(ms);
}

const String updateFoundKey = 'update.found.v1';
const String updatePendingKey = 'update.pending.v1';
const String updateInstalledKey = 'update.installed.v1';
const String updateDismissedKey = 'update.dismissed.v1';
const Duration updatePendingMax = Duration(days: 1);

String effectiveVersion(String current, String? installed) {
  if (installed != null && isNewerVersion(installed, current)) {
    return cleanVersion(installed) ?? current;
  }
  return current;
}

class InstallMark {
  const InstallMark({
    required this.version,
    required this.sha256,
    required this.at,
  });

  final String version;
  final String sha256;
  final int at;

  String encode() => jsonEncode({'v': version, 'sha': sha256, 'at': at});

  static InstallMark? decode(String? raw) {
    if (raw == null) return null;
    try {
      final j = jsonDecode(raw);
      if (j is! Map) return null;
      final v = j['v'];
      final sha = j['sha'];
      final at = j['at'];
      if (v is! String || sha is! String || at is! int) return null;
      return InstallMark(version: v, sha256: sha, at: at);
    } on FormatException {
      return null;
    }
  }
}

class MarkState {
  const MarkState({this.installed, this.pending});

  final InstallMark? installed;
  final InstallMark? pending;
}

MarkState settleMarks({
  required InstallMark? installed,
  required InstallMark? pending,
  required DateTime? updateTime,
  required DateTime now,
}) {
  if (pending == null) return MarkState(installed: installed);
  final done =
      updateTime != null && updateTime.millisecondsSinceEpoch >= pending.at;
  if (done) {
    final keep =
        installed != null &&
        !isNewerVersion(pending.version, installed.version);
    return MarkState(installed: keep ? installed : pending);
  }
  final age = now.millisecondsSinceEpoch - pending.at;
  if (age.isNegative || age > updatePendingMax.inMilliseconds) {
    return MarkState(installed: installed);
  }
  return MarkState(installed: installed, pending: pending);
}

Map<String, Object?> releaseToJson(ReleaseInfo r) => {
  'version': r.version,
  'notes': r.notes,
  'page': r.page.toString(),
  'apk': r.apk == null
      ? null
      : {
          'name': r.apk!.name,
          'size': r.apk!.size,
          'url': r.apk!.url.toString(),
          'sha256': r.apk!.sha256,
        },
};

ReleaseInfo? releaseFromJson(String? raw) {
  if (raw == null) return null;
  try {
    final j = jsonDecode(raw);
    if (j is! Map) return null;
    final version = j['version'];
    final notes = j['notes'];
    final page = j['page'];
    if (version is! String || cleanVersion(version) == null) return null;
    if (notes is! String || page is! String || !_isReleasePage(page)) {
      return null;
    }
    ReleaseApk? apk;
    final a = j['apk'];
    if (a is Map) {
      final name = a['name'];
      final size = a['size'];
      final url = a['url'];
      final sha = a['sha256'];
      if (name is String &&
          size is int &&
          size > 0 &&
          size <= updateApkMaxBytes &&
          url is String &&
          isAllowedDownload(url) &&
          (sha == null ||
              (sha is String && parseDigest('sha256:$sha') != null))) {
        apk = ReleaseApk(
          name: name,
          size: size,
          url: Uri.parse(url),
          sha256: sha as String?,
        );
      }
    }
    return ReleaseInfo(
      version: version,
      notes: notes,
      page: Uri.parse(page),
      apk: apk,
    );
  } on FormatException {
    return null;
  }
}

String releaseToJsonString(ReleaseInfo r) => jsonEncode(releaseToJson(r));
