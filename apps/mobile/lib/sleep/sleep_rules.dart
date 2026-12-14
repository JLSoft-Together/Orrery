import 'dart:convert';

const int sleepDefaultStart = 23 * 60;
const int sleepDefaultEnd = 7 * 60;
const Set<String> sleepWaitingKinds = {'permission', 'question', 'attention'};
const Set<String> sleepTallyKinds = {'done', 'error'};

class SleepConfig {
  const SleepConfig({
    this.enabled = false,
    this.startMin = sleepDefaultStart,
    this.endMin = sleepDefaultEnd,
    this.keepWaiting = false,
    this.keepError = false,
  });

  final bool enabled;
  final int startMin;
  final int endMin;
  final bool keepWaiting;
  final bool keepError;

  int get lengthMin {
    final raw = (endMin - startMin) % 1440;
    return raw == 0 ? 0 : raw;
  }

  SleepConfig copyWith({
    bool? enabled,
    int? startMin,
    int? endMin,
    bool? keepWaiting,
    bool? keepError,
  }) => SleepConfig(
    enabled: enabled ?? this.enabled,
    startMin: startMin ?? this.startMin,
    endMin: endMin ?? this.endMin,
    keepWaiting: keepWaiting ?? this.keepWaiting,
    keepError: keepError ?? this.keepError,
  );

  @override
  bool operator ==(Object other) =>
      other is SleepConfig &&
      other.enabled == enabled &&
      other.startMin == startMin &&
      other.endMin == endMin &&
      other.keepWaiting == keepWaiting &&
      other.keepError == keepError;

  @override
  int get hashCode =>
      Object.hash(enabled, startMin, endMin, keepWaiting, keepError);

  String encode() => jsonEncode({
    'on': enabled,
    's': startMin,
    'e': endMin,
    'w': keepWaiting,
    'x': keepError,
  });

  static SleepConfig decode(String? raw) {
    if (raw == null) return const SleepConfig();
    try {
      final v = jsonDecode(raw);
      if (v is! Map) return const SleepConfig();
      int minute(Object? x, int fallback) =>
          x is int && x >= 0 && x < 1440 ? x : fallback;
      return SleepConfig(
        enabled: v['on'] == true,
        startMin: minute(v['s'], sleepDefaultStart),
        endMin: minute(v['e'], sleepDefaultEnd),
        keepWaiting: v['w'] == true,
        keepError: v['x'] == true,
      );
    } on FormatException {
      return const SleepConfig();
    }
  }
}

DateTime _wall(DateTime at, Duration? offset) =>
    at.toUtc().add(offset ?? at.timeZoneOffset);

bool inSleep(SleepConfig c, DateTime at, {Duration? offset}) {
  if (!c.enabled || c.lengthMin == 0) return false;
  final w = _wall(at, offset);
  final minute = w.hour * 60 + w.minute;
  return (minute - c.startMin) % 1440 < c.lengthMin;
}

DateTime nightEnd(SleepConfig c, DateTime at, {Duration? offset}) {
  final off = offset ?? at.timeZoneOffset;
  final w = _wall(at, off);
  var end = DateTime.utc(w.year, w.month, w.day, c.endMin ~/ 60, c.endMin % 60);
  if (!end.isAfter(w)) end = end.add(const Duration(days: 1));
  return end.subtract(off);
}

DateTime nightStart(SleepConfig c, DateTime end) =>
    end.subtract(Duration(minutes: c.lengthMin));

String nightKey(DateTime end, {Duration? offset}) {
  final w = _wall(end, offset);
  String two(int n) => n.toString().padLeft(2, '0');
  return '${w.year}-${two(w.month)}-${two(w.day)}';
}

enum PushVolume { loud, quiet }

PushVolume pushVolume(
  SleepConfig c,
  String kind,
  DateTime at, {
  Duration? offset,
}) {
  if (!inSleep(c, at, offset: offset)) return PushVolume.loud;
  const alwaysLoud = {'security', 'open', 'apk', 'test'};
  if (alwaysLoud.contains(kind)) return PushVolume.loud;
  if (sleepWaitingKinds.contains(kind) && c.keepWaiting) return PushVolume.loud;
  if (kind == 'error' && c.keepError) return PushVolume.loud;
  return PushVolume.quiet;
}

class NightTally {
  const NightTally({
    required this.key,
    required this.end,
    this.done = 0,
    this.error = 0,
  });

  final String key;
  final DateTime end;
  final int done;
  final int error;

  NightTally add(String kind) => NightTally(
    key: key,
    end: end,
    done: kind == 'done' ? done + 1 : done,
    error: kind == 'error' ? error + 1 : error,
  );

  String encode() => jsonEncode({
    'k': key,
    'e': end.millisecondsSinceEpoch,
    'd': done,
    'x': error,
  });

  static NightTally? decode(String? raw) {
    if (raw == null) return null;
    try {
      final v = jsonDecode(raw);
      if (v is! Map) return null;
      final k = v['k'];
      final e = v['e'];
      final d = v['d'];
      final x = v['x'];
      if (k is! String || e is! int || d is! int || x is! int) return null;
      if (d < 0 || x < 0) return null;
      return NightTally(
        key: k,
        end: DateTime.fromMillisecondsSinceEpoch(e, isUtc: true),
        done: d,
        error: x,
      );
    } on FormatException {
      return null;
    }
  }
}

class NightSummary {
  const NightSummary({this.done = 0, this.error = 0, this.waiting = 0});

  final int done;
  final int error;
  final int waiting;

  bool get isEmpty => done == 0 && error == 0 && waiting == 0;

  @override
  bool operator ==(Object other) =>
      other is NightSummary &&
      other.done == done &&
      other.error == error &&
      other.waiting == waiting;

  @override
  int get hashCode => Object.hash(done, error, waiting);

  @override
  String toString() => 'NightSummary($done, $error, $waiting)';
}

NightSummary summarizeNight({
  required SleepConfig config,
  required DateTime end,
  required NightTally? tally,
  required Map<String, ({int count, DateTime at})> waiting,
}) {
  final start = nightStart(config, end);
  var waits = 0;
  for (final w in waiting.values) {
    if (!w.at.isBefore(start) && w.at.isBefore(end)) waits += w.count;
  }
  final same = tally != null && tally.end == end;
  return NightSummary(
    done: same ? tally.done : 0,
    error: same ? tally.error : 0,
    waiting: waits,
  );
}
