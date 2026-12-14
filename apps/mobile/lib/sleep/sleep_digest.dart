import 'package:clock/clock.dart';

import '../l10n/app_localizations.dart';
import '../push/push_notice.dart';
import '../push/waiting_record.dart';
import '../remote/secure_kv.dart';
import 'sleep_rules.dart';

const String sleepConfigKey = 'sleep.cfg.v1';
const String sleepTallyKey = 'sleep.log.v1';
const String sleepSentKey = 'sleep.sent.v1';
const String sleepPayloadKind = 'sleep';

Future<SleepConfig> readSleepConfig(SecureKv kv) async {
  try {
    return SleepConfig.decode(await kv.read(sleepConfigKey));
  } on Object {
    return const SleepConfig();
  }
}

Future<void> writeSleepConfig(SecureKv kv, SleepConfig config) =>
    kv.write(sleepConfigKey, config.encode());

abstract class DigestScheduler {
  Future<void> schedule(DateTime at, String title, String body, String payload);

  Future<void> cancel();
}

class NoDigestScheduler implements DigestScheduler {
  const NoDigestScheduler();

  @override
  Future<void> schedule(
    DateTime at,
    String title,
    String body,
    String payload,
  ) async {}

  @override
  Future<void> cancel() async {}
}

String digestBody(AppLocalizations l, NightSummary s) {
  final parts = [
    if (s.done > 0) l.sleepPartDone(s.done),
    if (s.error > 0) l.sleepPartError(s.error),
    if (s.waiting > 0) l.sleepPartWaiting(s.waiting),
  ];
  return l.sleepDigestBody(parts.join(', '));
}

class SleepDigest {
  SleepDigest({
    required this.kv,
    required this.scheduler,
    required this.localeCode,
    DateTime Function()? now,
    this.offset,
  }) : _now = now ?? (() => clock.now());

  final SecureKv kv;
  final DigestScheduler scheduler;
  final String Function() localeCode;
  final DateTime Function() _now;
  final Duration? offset;

  Future<NightTally?> _tally() async {
    try {
      return NightTally.decode(await kv.read(sleepTallyKey));
    } on Object {
      return null;
    }
  }

  Future<void> note(String kind) async {
    await settle();
    final config = await readSleepConfig(kv);
    final now = _now();
    if (!inSleep(config, now, offset: offset)) return;
    if (sleepTallyKinds.contains(kind)) {
      final end = nightEnd(config, now, offset: offset);
      var tally = await _tally();
      if (tally == null || tally.end != end) {
        tally = NightTally(
          key: nightKey(end, offset: offset),
          end: end,
        );
      }
      try {
        await kv.write(sleepTallyKey, tally.add(kind).encode());
      } on Object {
        return;
      }
    }
    await refresh();
  }

  Future<void> settle() async {
    final tally = await _tally();
    if (tally == null || tally.end.isAfter(_now())) return;
    try {
      await kv.write(sleepSentKey, tally.key);
      await kv.delete(sleepTallyKey);
    } on Object {
      return;
    }
  }

  Future<NightSummary?> pending() async {
    final config = await readSleepConfig(kv);
    if (!config.enabled) return null;
    final now = _now();
    final tally = await _tally();
    final DateTime end;
    if (tally != null && tally.end.isAfter(now)) {
      end = tally.end;
    } else if (inSleep(config, now, offset: offset)) {
      end = nightEnd(config, now, offset: offset);
    } else {
      return null;
    }
    String? sent;
    try {
      sent = await kv.read(sleepSentKey);
    } on Object {
      sent = null;
    }
    if (sent == nightKey(end, offset: offset)) return null;
    final waiting = await readPushedWaiting(kv, now: now);
    final summary = summarizeNight(
      config: config,
      end: end,
      tally: tally,
      waiting: {
        for (final e in waiting.entries)
          e.key: (count: e.value.count, at: e.value.at),
      },
    );
    return summary.isEmpty ? null : summary;
  }

  Future<void> refresh() async {
    await settle();
    final config = await readSleepConfig(kv);
    final summary = await pending();
    if (summary == null) {
      await _cancel();
      return;
    }
    final now = _now();
    final tally = await _tally();
    final end = tally != null && tally.end.isAfter(now)
        ? tally.end
        : nightEnd(config, now, offset: offset);
    final strings = pushStrings(localeCode());
    try {
      await scheduler.schedule(
        end,
        strings.sleepDigestTitle,
        digestBody(strings, summary),
        '{"k":"$sleepPayloadKind"}',
      );
    } on Object {
      return;
    }
  }

  Future<void> clear() async {
    try {
      await kv.delete(sleepTallyKey);
    } on Object {
      return;
    }
    await _cancel();
  }

  Future<void> _cancel() async {
    try {
      await scheduler.cancel();
    } on Object {
      return;
    }
  }
}
