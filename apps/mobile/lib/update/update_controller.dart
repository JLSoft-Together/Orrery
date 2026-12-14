import 'dart:async';

import 'package:clock/clock.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:package_info_plus/package_info_plus.dart';

import '../remote/secure_kv.dart';
import 'update_feed.dart';
import 'update_rules.dart';

enum UpdatePhase { idle, checking, upToDate, available, offline, failed }

class AppBuild {
  const AppBuild(this.version, this.updateTime);

  final String version;
  final DateTime? updateTime;
}

class UpdateState {
  const UpdateState({
    this.phase = UpdatePhase.idle,
    this.current = '',
    this.effective = '',
    this.release,
    this.dismissed,
  });

  final UpdatePhase phase;
  final String current;
  final String effective;
  final ReleaseInfo? release;
  final String? dismissed;

  bool get checking => phase == UpdatePhase.checking;

  bool get hasUpdate => phase == UpdatePhase.available && release != null;

  bool get showBanner => hasUpdate && dismissed != release!.version;

  UpdateState copyWith({
    UpdatePhase? phase,
    String? current,
    String? effective,
    ReleaseInfo? release,
    String? dismissed,
    bool clearRelease = false,
  }) => UpdateState(
    phase: phase ?? this.phase,
    current: current ?? this.current,
    effective: effective ?? this.effective,
    release: clearRelease ? null : (release ?? this.release),
    dismissed: dismissed ?? this.dismissed,
  );
}

final updateFeedProvider = Provider<ReleaseFeed>((ref) => HttpReleaseFeed());

final updateKvProvider = Provider<SecureKv>((ref) => FlutterSecureKv());

final appBuildProvider = Provider<Future<AppBuild>>((ref) async {
  try {
    final info = await PackageInfo.fromPlatform();
    return AppBuild(info.version, info.updateTime);
  } on Object {
    return const AppBuild('', null);
  }
});

final updateProvider = NotifierProvider<UpdateNotifier, UpdateState>(
  UpdateNotifier.new,
);

class UpdateNotifier extends Notifier<UpdateState> {
  bool _running = false;

  @override
  UpdateState build() => const UpdateState();

  SecureKv get _kv => ref.read(updateKvProvider);

  Future<String?> _read(String key) async {
    try {
      return await _kv.read(key);
    } on Object {
      return null;
    }
  }

  Future<void> _write(String key, String? value) async {
    try {
      if (value == null) {
        await _kv.delete(key);
      } else {
        await _kv.write(key, value);
      }
    } on Object {
      return;
    }
  }

  Future<String> _prepare(AppBuild build) async {
    final marks = settleMarks(
      installed: InstallMark.decode(await _read(updateInstalledKey)),
      pending: InstallMark.decode(await _read(updatePendingKey)),
      updateTime: build.updateTime,
      now: clock.now(),
    );
    await _write(updateInstalledKey, marks.installed?.encode());
    await _write(updatePendingKey, marks.pending?.encode());
    final effective = effectiveVersion(build.version, marks.installed?.version);
    final dismissed = await _read(updateDismissedKey);
    final found = releaseFromJson(await _read(updateFoundKey));
    if (!ref.mounted) return effective;
    final fresh = found != null && isNewerVersion(found.version, effective);
    if (found != null && !fresh) await _write(updateFoundKey, null);
    state = state.copyWith(
      current: build.version,
      effective: effective,
      dismissed: dismissed,
      phase: fresh ? UpdatePhase.available : null,
      release: fresh ? found : null,
      clearRelease: !fresh,
    );
    return effective;
  }

  Future<void> checkOnLaunch() async {
    final build = await ref.read(appBuildProvider);
    if (!ref.mounted || build.version.isEmpty) return;
    await _prepare(build);
    if (!ref.mounted) return;
    final last = parseCheckStamp(await _read(updateCheckKey(build.version)));
    if (!shouldCheck(now: clock.now(), last: last)) return;
    await _check(build.version, quiet: true);
  }

  Future<void> checkNow() async {
    final build = await ref.read(appBuildProvider);
    if (!ref.mounted) return;
    if (state.effective.isEmpty) await _prepare(build);
    if (!ref.mounted) return;
    await _check(build.version, quiet: false);
  }

  Future<void> _check(String current, {required bool quiet}) async {
    if (_running) return;
    _running = true;
    final before = state;
    if (!quiet) {
      state = state.copyWith(phase: UpdatePhase.checking, clearRelease: true);
    }
    try {
      final result = await ref.read(updateFeedProvider).latest();
      if (!ref.mounted) return;
      switch (result) {
        case FeedFailure(:final offline):
          state = quiet
              ? before
              : state.copyWith(
                  phase: offline ? UpdatePhase.offline : UpdatePhase.failed,
                );
        case FeedRelease(:final release):
          if (current.isNotEmpty) {
            await _write(
              updateCheckKey(current),
              '${clock.now().millisecondsSinceEpoch}',
            );
          }
          if (!ref.mounted) return;
          final newer =
              release != null &&
              isNewerVersion(release.version, state.effective);
          await _write(
            updateFoundKey,
            newer ? releaseToJsonString(release) : null,
          );
          state = newer
              ? state.copyWith(phase: UpdatePhase.available, release: release)
              : state.copyWith(phase: UpdatePhase.upToDate, clearRelease: true);
      }
    } finally {
      _running = false;
    }
  }

  Future<void> markInstalling(ReleaseInfo release) async {
    final sha = release.apk?.sha256;
    if (sha == null) return;
    await _write(
      updatePendingKey,
      InstallMark(
        version: release.version,
        sha256: sha,
        at: clock.now().millisecondsSinceEpoch,
      ).encode(),
    );
  }

  Future<void> dismiss() async {
    final release = state.release;
    if (release == null) return;
    state = state.copyWith(dismissed: release.version);
    await _write(updateDismissedKey, release.version);
  }
}
