import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../../remote/protocol.dart';
import '../../remote/role_provider.dart';
import '../commands.dart';
import '../danger_guard.dart';
import '../run/run_log_page.dart';
import '../theme/orrery_shape.dart';
import '../theme/orrery_theme.dart';
import '../viewers/async_panel.dart';
import '../viewers/viewer_api.dart';
import '../widgets/common.dart';
import '../workspace/machine_scope.dart';
import 'test_dev_model.dart';

const Duration _shotWait = Duration(seconds: 25);
const double _tap = 44;

class TestDevPage extends ConsumerStatefulWidget {
  const TestDevPage({super.key, required this.machineId});

  final String machineId;

  @override
  ConsumerState<TestDevPage> createState() => _TestDevPageState();
}

class _TestDevPageState extends ConsumerState<TestDevPage> {
  late final ViewerApi _api = ref.read(viewerApiProvider(widget.machineId));
  StreamSubscription<JsonMap>? _sub;
  TestDevView? _view;
  Object? _error;
  bool _loading = true;
  String? _session;
  final Map<String, TestShot> _shots = {};
  final Set<String> _busy = {};

  @override
  void initState() {
    super.initState();
    _sub = _api.events.listen((event) {
      final t = event['t'];
      if (t == 'device.role' || t == 'hello') _load();
    });
    _load();
  }

  @override
  void dispose() {
    _sub?.cancel();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final reply = await _api.call('qa.devices');
      if (!mounted) return;
      setState(() {
        _view = TestDevView.parse(reply.data);
        _session = _view!.appFor(_session)?.session;
        _error = null;
        _loading = false;
      });
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        _error = error;
        _loading = false;
      });
    }
  }

  String _errorText(AppLocalizations l, Object error) {
    if (error is! ViewerFailure) return viewerErrorText(l, error);
    return switch (testErrorOf(error.code)) {
      TestError.notConnected => l.qdErrNotConnected,
      TestError.noApk => l.qdErrNoApk,
      TestError.noLauncher => l.qdErrNoLauncher,
      TestError.launch => l.qdErrLaunch,
      TestError.secure => l.qdErrSecure,
      TestError.capture => l.qdErrCapture,
      TestError.signature => l.qdErrSignature,
      TestError.storage => l.qdErrStorage,
      TestError.downgrade => l.qdErrDowngrade,
      TestError.unauthorized => l.qdErrUnauthorized,
      TestError.adb => l.qdErrAdb,
      TestError.other => switch (error.code) {
        'denied' || 'timeout' || 'busy' => viewerErrorText(l, error),
        _ => l.qdErrAction(error.code),
      },
    };
  }

  Future<void> _run(TestAction action, TestDevice device) async {
    final l = context.l10n;
    final app = _view?.appFor(_session);
    if (action.dangerous && !await authorizeNow(context)) {
      if (mounted) toast(context, l.qdAuthFailed);
      return;
    }
    if (!mounted) return;
    setState(() => _busy.add(device.id));
    try {
      final shot = action == TestAction.shot;
      final reply = await _api.call(
        shot ? 'qa.shot' : 'qa.act',
        actionFields(action, device, app),
        shot ? _shotWait : slowCommand,
      );
      if (!mounted) return;
      if (reply.cancelled) {
        toast(context, l.vCancelled);
      } else if (reply.pending) {
        toast(context, l.vWaitConfirm);
      } else if (shot) {
        final parsed = TestShot.parse(reply.data, DateTime.now());
        if (parsed == null) {
          toast(context, l.qdErrCapture);
        } else {
          setState(() => _shots[device.id] = parsed);
        }
      } else {
        toast(context, action == TestAction.launch ? l.qdOpened : l.qdDone);
      }
    } on Object catch (error) {
      if (mounted) toast(context, _errorText(l, error));
    } finally {
      if (mounted) setState(() => _busy.remove(device.id));
    }
  }

  void _openLog(TestApp app) => Navigator.of(context).push(
    machineRoute<void>(
      widget.machineId,
      (_) => RunLogPage(
        machineId: widget.machineId,
        sessionId: app.session,
        title: app.name.isEmpty ? app.pkg : app.name,
        cwd: app.cwd,
      ),
    ),
  );

  void _openShot(TestDevice device, TestShot shot) => Navigator.of(context)
      .push(
        MaterialPageRoute<void>(
          builder: (_) => Scaffold(
            appBar: AppBar(title: Text(device.name)),
            body: InteractiveViewer(
              maxScale: 5,
              child: Center(
                child: Image.memory(shot.bytes, gaplessPlayback: true),
              ),
            ),
          ),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final view = _view;
    return Scaffold(
      appBar: AppBar(
        title: Text(l.qdTitle),
        actions: [
          IconButton(
            tooltip: l.retry,
            onPressed: _loading ? null : _load,
            icon: const Icon(Icons.refresh_rounded),
          ),
        ],
      ),
      body: view == null
          ? (_error != null
                ? ErrorState(
                    message: viewerErrorText(l, _error!),
                    onRetry: _load,
                  )
                : const Center(child: CircularProgressIndicator()))
          : RefreshIndicator(onRefresh: _load, child: _body(context, view)),
    );
  }

  Widget _body(BuildContext context, TestDevView view) {
    final l = context.l10n;
    final app = view.appFor(_session);
    final full =
        view.full && ref.watch(machineRoleProvider(widget.machineId)).canFull;
    return ListView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 32),
      children: [
        if (!full) _LockedNote(text: l.qdLocked),
        if (view.apps.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 8),
            child: Text(l.qdNoApps),
          )
        else
          DropdownButtonFormField<String>(
            key: const ValueKey('qd-app'),
            initialValue: app?.session,
            isExpanded: true,
            decoration: InputDecoration(labelText: l.qdApp),
            items: [
              for (final a in view.apps)
                DropdownMenuItem(
                  value: a.session,
                  child: Text(a.label, overflow: TextOverflow.ellipsis),
                ),
            ],
            onChanged: (v) => setState(() => _session = v),
          ),
        const SizedBox(height: 12),
        if (!view.adb)
          EmptyState(icon: Icons.usb_off_rounded, text: l.qdNoAdb)
        else if (view.devices.isEmpty)
          EmptyState(icon: Icons.phone_android_rounded, text: l.qdNoDevices)
        else
          for (final d in view.devices)
            _DeviceCard(
              device: d,
              app: app,
              full: full,
              busy: _busy.contains(d.id),
              shot: _shots[d.id],
              onAction: (a) => _run(a, d),
              onShot: (s) => _openShot(d, s),
              onLog: app == null ? null : () => _openLog(app),
            ),
      ],
    );
  }
}

class _LockedNote extends StatelessWidget {
  const _LockedNote({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    return Container(
      key: const ValueKey('qd-locked'),
      margin: const EdgeInsets.only(bottom: 12),
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: c.raised,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: c.line),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(Icons.lock_outline_rounded, size: 18, color: c.inkMuted),
          const SizedBox(width: 8),
          Expanded(
            child: Text(text, style: TextStyle(color: c.inkMuted)),
          ),
        ],
      ),
    );
  }
}

class _DeviceCard extends StatelessWidget {
  const _DeviceCard({
    required this.device,
    required this.app,
    required this.full,
    required this.busy,
    required this.shot,
    required this.onAction,
    required this.onShot,
    required this.onLog,
  });

  final TestDevice device;
  final TestApp? app;
  final bool full;
  final bool busy;
  final TestShot? shot;
  final ValueChanged<TestAction> onAction;
  final ValueChanged<TestShot> onShot;
  final VoidCallback? onLog;

  String _label(AppLocalizations l, TestAction a) => switch (a) {
    TestAction.install => l.qdInstall,
    TestAction.launch => l.qdLaunch,
    TestAction.shot => l.qdShot,
    TestAction.clear => l.qdClear,
    TestAction.reinstall => l.qdReinstall,
  };

  IconData _icon(TestAction a) => switch (a) {
    TestAction.install => Icons.system_update_rounded,
    TestAction.launch => Icons.play_arrow_rounded,
    TestAction.shot => Icons.photo_camera_outlined,
    TestAction.clear => Icons.cleaning_services_outlined,
    TestAction.reinstall => Icons.restart_alt_rounded,
  };

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final scheme = Theme.of(context).colorScheme;
    final colors = context.statusColors;
    final color = device.ready ? colors.done : colors.warning;
    final current = shot;
    return Card(
      key: ValueKey('qd-device-${device.id}'),
      elevation: 0,
      color: scheme.surface,
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Icon(
                  device.emulator
                      ? Icons.devices_other_rounded
                      : Icons.phone_android_rounded,
                  size: 20,
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    device.emulator
                        ? '${device.name}, ${l.qdEmulator}'
                        : device.name,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
                Icon(
                  device.ready
                      ? Icons.check_circle_rounded
                      : Icons.error_outline_rounded,
                  size: 16,
                  color: color,
                ),
                const SizedBox(width: 4),
                Text(
                  device.ready ? l.qdOnline : l.qdNotReady,
                  style: TextStyle(color: color, fontWeight: FontWeight.w700),
                ),
              ],
            ),
            const SizedBox(height: 10),
            if (current == null)
              Container(
                height: 72,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: scheme.surfaceContainerHigh,
                  borderRadius: BorderRadius.circular(10),
                ),
                child: Text(
                  l.qdNoShot,
                  style: TextStyle(color: scheme.onSurfaceVariant),
                ),
              )
            else
              Semantics(
                button: true,
                label: l.qdShotLabel(device.name),
                child: InkWell(
                  onTap: () => onShot(current),
                  borderRadius: BorderRadius.circular(10),
                  child: Column(
                    children: [
                      ClipRRect(
                        borderRadius: BorderRadius.circular(10),
                        child: ConstrainedBox(
                          constraints: const BoxConstraints(maxHeight: 320),
                          child: Image.memory(
                            current.bytes,
                            fit: BoxFit.contain,
                            gaplessPlayback: true,
                            excludeFromSemantics: true,
                          ),
                        ),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        l.qdShotAt(clock(current.at)),
                        style: TextStyle(
                          color: scheme.onSurfaceVariant,
                          fontSize: 12,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            const SizedBox(height: 10),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final a in TestAction.values)
                  Semantics(
                    label: l.qdActionOn(_label(l, a), device.name),
                    excludeSemantics: true,
                    button: true,
                    enabled: actionEnabled(
                      a,
                      full: full,
                      device: device,
                      app: app,
                      busy: busy,
                    ),
                    child: OutlinedButton.icon(
                      key: ValueKey('qd-${a.wire}-${device.id}'),
                      style: OutlinedButton.styleFrom(
                        minimumSize: const Size(_tap, _tap),
                        foregroundColor: a.dangerous ? scheme.error : null,
                      ),
                      onPressed:
                          actionEnabled(
                            a,
                            full: full,
                            device: device,
                            app: app,
                            busy: busy,
                          )
                          ? () => onAction(a)
                          : null,
                      icon: Icon(_icon(a), size: 18),
                      label: Text(_label(l, a)),
                    ),
                  ),
                if (onLog != null)
                  OutlinedButton.icon(
                    key: ValueKey('qd-log-${device.id}'),
                    style: OutlinedButton.styleFrom(
                      minimumSize: const Size(_tap, _tap),
                    ),
                    onPressed: onLog,
                    icon: const Icon(Icons.subject_rounded, size: 18),
                    label: Text(l.qdLog),
                  ),
              ],
            ),
            if (busy)
              const Padding(
                padding: EdgeInsets.only(top: 10),
                child: LinearProgressIndicator(),
              ),
          ],
        ),
      ),
    );
  }
}
