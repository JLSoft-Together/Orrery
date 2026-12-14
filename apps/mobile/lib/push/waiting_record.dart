import 'dart:convert';

import '../remote/secure_kv.dart';
import 'push_notice.dart';
import 'waiting_update.dart';

const String pushWaitingKey = 'push.waiting.v1';
const Duration pushWaitingMaxAge = Duration(days: 7);
const int pushWaitingMaxMachines = 64;

class PushedWaiting {
  const PushedWaiting(this.count, this.at);

  final int count;
  final DateTime at;

  @override
  bool operator ==(Object other) =>
      other is PushedWaiting && other.count == count && other.at == at;

  @override
  int get hashCode => Object.hash(count, at);
}

Future<Map<String, PushedWaiting>> readPushedWaiting(
  SecureKv kv, {
  DateTime? now,
}) async {
  final String? raw;
  try {
    raw = await kv.read(pushWaitingKey);
  } on Object {
    return const {};
  }
  if (raw == null) return const {};
  final cutoff = (now ?? DateTime.now()).subtract(pushWaitingMaxAge);
  try {
    final value = jsonDecode(raw);
    if (value is! Map) return const {};
    final out = <String, PushedWaiting>{};
    for (final entry in value.entries) {
      final item = entry.value;
      if (entry.key is! String || item is! List || item.length != 2) continue;
      final count = item[0];
      final ms = item[1];
      if (count is! int || ms is! int || count < 0) continue;
      final at = DateTime.fromMillisecondsSinceEpoch(ms);
      if (at.isBefore(cutoff)) continue;
      out[entry.key as String] = PushedWaiting(count, at);
    }
    return out;
  } on FormatException {
    return const {};
  }
}

Future<bool> recordPushedWaiting(
  SecureKv kv,
  Map<String, String> data,
  DateTime at,
) async {
  final machine = data['m'];
  if (machine == null || !pushMachinePattern.hasMatch(machine)) return false;
  final update = parseWaiting(data);
  if (update == null) return false;
  final map = {...await readPushedWaiting(kv, now: at)};
  map[machine] = PushedWaiting(update.count, at);
  if (map.length > pushWaitingMaxMachines) {
    final oldest = map.entries.reduce(
      (a, b) => a.value.at.isBefore(b.value.at) ? a : b,
    );
    map.remove(oldest.key);
  }
  try {
    await kv.write(
      pushWaitingKey,
      jsonEncode({
        for (final e in map.entries)
          e.key: [e.value.count, e.value.at.millisecondsSinceEpoch],
      }),
    );
    return true;
  } on Object {
    return false;
  }
}

int effectiveWaiting({
  required int cached,
  required DateTime? cachedAt,
  required PushedWaiting? pushed,
  required bool live,
}) {
  if (live || pushed == null) return cached;
  if (cachedAt == null || pushed.at.isAfter(cachedAt)) return pushed.count;
  return cached;
}
