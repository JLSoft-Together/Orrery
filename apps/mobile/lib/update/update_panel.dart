import 'dart:io';

import 'package:flutter/material.dart';

import '../install/apk_flow.dart';
import '../install/apk_install_host.dart';
import '../install/apk_io.dart';
import '../install/apk_offer.dart';
import '../l10n/app_localizations.dart';
import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import 'update_rules.dart';
import 'update_source.dart';

ApkOffer offerOf(ReleaseInfo release) {
  final apk = release.apk!;
  return ApkOffer(
    urls: [apk.url],
    size: apk.size,
    sha256: apk.sha256!,
    exp: updateFarFutureExp,
    app: 'Orrery Remote',
    variant: release.version,
  );
}

String updateErrorText(AppLocalizations l, ApkError error) => switch (error) {
  ApkError.space => l.apkErrSpace,
  ApkError.size => l.apkErrSize,
  ApkError.sha => l.apkErrSha,
  ApkError.installFailed => l.apkErrInstall,
  ApkError.interrupted => l.apkErrInterrupted,
  ApkError.permission => l.apkNeedPermission,
  ApkError.expired ||
  ApkError.lan ||
  ApkError.relay ||
  ApkError.invalid => l.updErrNetwork,
};

class UpdateInstallPanel extends StatefulWidget {
  const UpdateInstallPanel({
    super.key,
    required this.release,
    this.source,
    this.installer,
    this.dir,
    this.onStarted,
  });

  final VoidCallback? onStarted;

  final ReleaseInfo release;
  final ApkSource? source;
  final ApkInstaller? installer;
  final Directory? dir;

  @override
  State<UpdateInstallPanel> createState() => _UpdateInstallPanelState();
}

class _UpdateInstallPanelState extends State<UpdateInstallPanel>
    with WidgetsBindingObserver {
  ApkInstallFlow? _flow;
  bool _inSettings = false;

  ApkInstaller get _installer =>
      widget.installer ?? const ChannelApkInstaller();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    final flow = _flow;
    if (flow != null) {
      flow.removeListener(_changed);
      flow.cancel();
      flow.dispose();
    }
    super.dispose();
  }

  bool _reported = false;

  void _changed() {
    if (_flow?.state.phase == ApkPhase.started && !_reported) {
      _reported = true;
      widget.onStarted?.call();
    }
    if (mounted) setState(() {});
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state != AppLifecycleState.resumed || !_inSettings) return;
    _inSettings = false;
    if (_flow?.state.phase == ApkPhase.needPermission) _flow?.start();
  }

  Future<void> _start() async {
    var flow = _flow;
    if (flow == null) {
      final dir = widget.dir ?? await apkDirectory();
      if (!mounted) return;
      flow = ApkInstallFlow(
        offer: offerOf(widget.release),
        source: widget.source ?? RedirectApkSource(),
        installer: _installer,
        dir: dir,
      )..addListener(_changed);
      _flow = flow;
    }
    await flow.start();
  }

  Future<void> _settings() async {
    _inSettings = true;
    await _installer.openSettings();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final apk = widget.release.apk;
    if (apk == null) {
      return Text(l.updNoApk, style: TextStyle(color: c.inkMuted));
    }
    if (!apk.installable) {
      return Text(l.updNoDigest, style: TextStyle(color: c.inkMuted));
    }
    final s = _flow?.state ?? const ApkInstallState(ApkPhase.idle);
    final failed = s.phase == ApkPhase.failed;
    final status = switch (s.phase) {
      ApkPhase.idle => null,
      ApkPhase.downloading =>
        s.fraction == null
            ? l.apkDownloading
            : l.updDownloading((s.fraction! * 100).floor()),
      ApkPhase.verifying => l.apkVerifying,
      ApkPhase.installing => l.apkInstalling,
      ApkPhase.started => l.apkStarted,
      ApkPhase.needPermission => l.apkNeedPermission,
      ApkPhase.failed => updateErrorText(l, s.error ?? ApkError.interrupted),
    };
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (s.busy)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: LinearProgressIndicator(
              key: const ValueKey('upd-progress'),
              value: s.phase == ApkPhase.downloading ? s.fraction : null,
            ),
          ),
        if (status != null)
          Semantics(
            liveRegion: true,
            child: Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: Text(
                status,
                key: const ValueKey('upd-status'),
                style: TextStyle(color: failed ? c.error : c.inkMuted),
              ),
            ),
          ),
        if (s.phase == ApkPhase.idle || failed)
          OrreryButton(
            key: const ValueKey('upd-install'),
            label: failed ? l.apkRetry : l.updInstall,
            icon: Icons.download_rounded,
            onPressed: _start,
          ),
        if (s.phase == ApkPhase.needPermission) ...[
          OrreryButton(
            key: const ValueKey('upd-settings'),
            label: l.apkOpenSettings,
            onPressed: _settings,
          ),
          const SizedBox(height: 8),
          OrreryButton(
            key: const ValueKey('upd-retry'),
            label: l.apkRetry,
            kind: ButtonKind.secondary,
            onPressed: _flow?.start,
          ),
        ],
        if (s.phase == ApkPhase.downloading)
          OrreryButton(
            key: const ValueKey('upd-cancel'),
            label: l.apkCancel,
            kind: ButtonKind.secondary,
            onPressed: _flow?.cancel,
          ),
      ],
    );
  }
}
