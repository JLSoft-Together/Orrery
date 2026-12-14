import 'dart:convert';
import 'dart:ui';

import 'package:flutter/foundation.dart' show kDebugMode;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:orrery_remote/app/bootstrap.dart';
import 'package:orrery_remote/app/deep_link_host.dart';
import 'package:orrery_remote/app/home_page.dart';
import 'package:orrery_remote/app/link_source.dart';
import 'package:orrery_remote/install/apk_install_host.dart';
import 'package:orrery_remote/push/pause_prompt.dart';
import 'package:orrery_remote/push/push_providers.dart';
import 'package:orrery_remote/push/push_service.dart';
import 'package:orrery_remote/security/app_lock.dart';
import 'package:orrery_remote/security/device_auth.dart';
import 'package:orrery_remote/security/lock_gate.dart';
import 'package:orrery_remote/security/privacy_screen.dart';
import 'package:orrery_remote/remote/chat_last.dart';
import 'package:orrery_remote/remote/last_machine.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/ui/away/away_controller.dart';
import 'package:orrery_remote/ui/theme/orrery_theme.dart';
import 'package:orrery_remote/ui/workspace/workspace_page.dart';
import 'package:orrery_remote/ui/ui_providers.dart';
import 'package:orrery_remote/remote/providers.dart';
import 'package:orrery_remote/remote/remote_host.dart';
import 'package:orrery_remote/src/rust/api/simple.dart';
import 'package:orrery_remote/src/rust/frb_generated.dart';
import 'package:orrery_remote/src/spike/spike_page.dart';
import 'package:xterm/xterm.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  final version = protoVersion();
  final echoed = echo(bytes: utf8.encode('Tiếng Việt ⬛'));
  final host = await buildRemoteHost();
  final lock = AppLock(
    auth: LocalDeviceAuth(),
    kv: FlutterSecureKv(),
    elapsedRealtime: const PrivacyScreen().elapsedRealtime,
    reason: () =>
        lookupAppLocalizations(PlatformDispatcher.instance.locale).lockReason,
  );
  await lock.load();
  await host.setLocked(lock.locked);
  final push = await buildPushService(host);
  await host.startAll();
  final lastStore = KvLastMachineStore(FlutterSecureKv());
  final launch = launchMachineId(
    host.machines.all,
    await lastStore.read(),
    chatReady: (id) => host.bundle(id).store.view.chatEnabled,
  );
  runApp(
    ProviderScope(
      overrides: [
        remoteHostProvider.overrideWithValue(host),
        pushServiceProvider.overrideWithValue(push),
        lastMachineStoreProvider.overrideWithValue(lastStore),
        launchMachineProvider.overrideWithValue(launch),
      ],
      child: OrreryRemoteApp(
        rustStatus: 'proto_version = $version, echo = ${echoed.length} bytes',
        host: host,
        launchMachineId: launch,
        push: push,
        lock: lock,
        linkSource: MergedLinkSource([const AppLinksSource(), ?push]),
      ),
    ),
  );
}

class OrreryRemoteApp extends StatefulWidget {
  const OrreryRemoteApp({
    super.key,
    required this.rustStatus,
    this.terminal,
    this.host,
    this.launchMachineId,
    this.push,
    this.lock,
    this.linkSource = const AppLinksSource(),
  });

  final String rustStatus;
  final Terminal? terminal;
  final RemoteHost? host;
  final String? launchMachineId;
  final PushService? push;
  final AppLock? lock;
  final LinkSource linkSource;

  @override
  State<OrreryRemoteApp> createState() => _OrreryRemoteAppState();
}

class _OrreryRemoteAppState extends State<OrreryRemoteApp>
    with WidgetsBindingObserver {
  final GlobalKey<NavigatorState> _navigator = GlobalKey<NavigatorState>();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    widget.lock?.addListener(_onLockChanged);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted || widget.host == null) return;
      ProviderScope.containerOf(context, listen: false).read(awayProvider);
    });
  }

  void _onLockChanged() {
    final lock = widget.lock;
    if (lock != null) widget.host?.setLocked(lock.enabled && lock.locked);
  }

  @override
  void dispose() {
    widget.lock?.removeListener(_onLockChanged);
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    final host = widget.host;
    if (host == null) return;
    final away = ProviderScope.containerOf(
      context,
      listen: false,
    ).read(awayProvider.notifier);
    switch (state) {
      case AppLifecycleState.resumed:
        away.back();
        widget.lock?.appResumed();
        host.setForeground(true);
        widget.push?.refreshPermission();
      case AppLifecycleState.paused:
      case AppLifecycleState.hidden:
      case AppLifecycleState.detached:
        away.leave();
        widget.lock?.appPaused();
        host.setForeground(false);
      case AppLifecycleState.inactive:
    }
  }

  void _openSpike() {
    _navigator.currentState?.push(
      MaterialPageRoute<void>(
        builder: (_) =>
            SpikePage(rustStatus: widget.rustStatus, terminal: widget.terminal),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    if (widget.host == null) {
      return MaterialApp(
        navigatorKey: _navigator,
        title: 'Orrery Remote',
        debugShowCheckedModeBanner: false,
        theme: buildOrreryTheme(RemoteTheme.fallback, Brightness.dark),
        home: SpikePage(
          rustStatus: widget.rustStatus,
          terminal: widget.terminal,
        ),
      );
    }
    return Consumer(
      builder: (context, ref, _) {
        final remote = ref.watch(remoteThemeProvider);
        final locale = ref.watch(remoteLocaleProvider);
        return MaterialApp(
          navigatorKey: _navigator,
          onGenerateTitle: (context) => AppLocalizations.of(context).appTitle,
          debugShowCheckedModeBanner: false,
          theme: buildOrreryTheme(remote, Brightness.light),
          darkTheme: buildOrreryTheme(remote, Brightness.dark),
          themeMode: remote.mode,
          locale: locale,
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          supportedLocales: AppLocalizations.supportedLocales,
          builder: (context, child) {
            final content = PausePromptHost(
              push: widget.push,
              navigatorKey: _navigator,
              child: ApkInstallHost(
                lock: widget.lock,
                push: widget.push,
                navigatorKey: _navigator,
                child: DeepLinkHost(
                  navigatorKey: _navigator,
                  source: widget.linkSource,
                  lock: widget.lock,
                  child: child ?? const SizedBox.shrink(),
                ),
              ),
            );
            final lock = widget.lock;
            return lock == null
                ? content
                : LockGate(lock: lock, child: content);
          },
          home: widget.launchMachineId != null
              ? WorkspacePage(machineId: widget.launchMachineId!)
              : HomePage(
                  onOpenSpike: kDebugMode ? _openSpike : null,
                  lock: widget.lock,
                ),
        );
      },
    );
  }
}
