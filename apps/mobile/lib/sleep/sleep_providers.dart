import 'dart:async';
import 'dart:ui';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../remote/secure_kv.dart';
import 'local_digest.dart';
import 'sleep_digest.dart';
import 'sleep_rules.dart';

final sleepKvProvider = Provider<SecureKv>((ref) => FlutterSecureKv());

final sleepSchedulerProvider = Provider<DigestScheduler>(
  (ref) => LocalDigestScheduler(),
);

class SleepNotifier extends Notifier<SleepConfig> {
  bool _touched = false;

  SleepDigest get _digest => SleepDigest(
    kv: ref.read(sleepKvProvider),
    scheduler: ref.read(sleepSchedulerProvider),
    localeCode: () => PlatformDispatcher.instance.locale.languageCode,
  );

  @override
  SleepConfig build() {
    unawaited(sync());
    return const SleepConfig();
  }

  Future<void> sync() async {
    final config = await readSleepConfig(ref.read(sleepKvProvider));
    if (!ref.mounted) return;
    if (!_touched) state = config;
    await _digest.refresh();
  }

  Future<void> update(SleepConfig next) async {
    _touched = true;
    state = next;
    final kv = ref.read(sleepKvProvider);
    try {
      await writeSleepConfig(kv, next);
    } on Object {
      return;
    }
    if (next.enabled) {
      await _digest.refresh();
    } else {
      await _digest.clear();
    }
  }
}

final sleepProvider = NotifierProvider<SleepNotifier, SleepConfig>(
  SleepNotifier.new,
);
