import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../media/media_flow.dart';
import '../media/media_prefs.dart';
import '../media/media_providers.dart';
import '../remote/chat_last.dart';
import '../remote/desktop_caps.dart';
import '../remote/link_state.dart';
import '../remote/providers.dart';
import '../ui/chat/chat_media.dart' show mediaErrorText;
import '../ui/chat/chat_screen.dart';
import '../ui/commands.dart';
import '../ui/kit/kit.dart';
import '../ui/model/workspace_model.dart';
import '../ui/multi_machine_providers.dart';
import '../ui/run/crash_send.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/ui_providers.dart';
import '../ui/viewers/viewer_api.dart';
import '../ui/widgets/common.dart';
import '../ui/workspace/machine_scope.dart';
import '../ui/workspace/pane_picker.dart';
import 'share_insert.dart';
import 'share_model.dart';
import 'share_widgets.dart';

class SharePage extends ConsumerStatefulWidget {
  const SharePage({super.key, required this.content});

  final SharedContent content;

  @override
  ConsumerState<SharePage> createState() => _SharePageState();
}

class _SharePageState extends ConsumerState<SharePage> {
  late final OpenMachines _open;
  List<String> _entered = const [];
  String? _machineId;
  String? _paneKey;
  bool _dropSecrets = true;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _open = ref.read(openMachinesProvider.notifier);
    final ids = [
      for (final m in ref.read(machinesProvider))
        if (!m.revoked) m.id,
    ];
    _entered = ids;
    Future.microtask(() {
      for (final id in ids) {
        _open.enter(id);
      }
    });
  }

  @override
  void dispose() {
    final ids = _entered;
    final open = _open;
    Future.microtask(() {
      for (final id in ids) {
        open.leave(id);
      }
    });
    super.dispose();
  }

  List<(TabInfo, PaneInfo)> _panes(String id) {
    if (!ref.watch(machineViewProvider(id).select((v) => v.chatEnabled))) {
      return const [];
    }
    return agentPanesFor(ref.watch(workspaceModelProvider(id)), '');
  }

  void _pickMachine(String id) {
    ref.read(activeMachineProvider.notifier).select(id);
    setState(() {
      _machineId = id;
      _paneKey = null;
    });
  }

  Future<void> _insert(String machineId, TabInfo tab, PaneInfo pane) async {
    if (_busy) return;
    final l = context.l10n;
    final content = widget.content;
    final nav = Navigator.of(context);
    final draft = ref.read(crashDraftProvider.notifier);
    final call = ref.read(viewerApiProvider(machineId)).call;
    final prefs = ref.read(mediaPrefsProvider);
    final root = tab.project ?? pane.cwd;
    final hasPut = hasDesktopCap(
      ref.read(machineViewProvider(machineId)).hello,
      putCap,
    );
    if (content.kind == ShareKind.image && (!hasPut || root == null)) {
      toast(context, l.shareNoUpload);
      return;
    }
    setState(() => _busy = true);
    try {
      final text = await buildInsertText(
        content: content,
        dropSecrets: _dropSecrets,
        uploadImage: () => sharedImagePath(
          call: call,
          root: root ?? '',
          prefs: prefs,
          bytes: content.bytes!,
        ),
      );
      if (!mounted) return;
      draft.put(pane.key, text);
      toast(context, l.shareInserted);
      nav.pushReplacement(
        machineRoute<void>(
          machineId,
          (_) => ChatScreen(machineId: machineId, paneKey: pane.key),
        ),
      );
    } on MediaFailure catch (error) {
      if (mounted) toast(context, mediaErrorText(l, error.error));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final content = widget.content;
    final plan = planShare(content, dropSecrets: _dropSecrets);
    final machines = ref
        .watch(machinesProvider)
        .where((m) => !m.revoked)
        .toList();
    final labels = ref.watch(machineLabelsProvider);
    final machineId = _machineId;
    final panes = machineId == null
        ? const <(TabInfo, PaneInfo)>[]
        : _panes(machineId);
    (TabInfo, PaneInfo)? chosen;
    for (final item in panes) {
      if (item.$2.key == _paneKey) chosen = item;
    }
    return Scaffold(
      appBar: AppBar(title: Text(l.shareTitle)),
      body: SafeArea(
        child: Column(
          children: [
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
                children: [
                  SharePreview(content: content, plan: plan),
                  if (plan.secrets > 0)
                    ShareSecretSwitch(
                      count: plan.secrets,
                      value: _dropSecrets,
                      onChanged: (v) => setState(() => _dropSecrets = v),
                    ),
                  if (plan.truncated)
                    ShareNotice(
                      icon: Icons.content_cut_rounded,
                      text: l.shareTruncated(maxShareTextBytes ~/ 1024),
                    ),
                  const SizedBox(height: 20),
                  Text(
                    l.shareMachine,
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.w700,
                      color: c.inkMuted,
                    ),
                  ),
                  const SizedBox(height: 8),
                  if (machines.isEmpty)
                    Text(l.shareNoMachine, style: TextStyle(color: c.inkMuted)),
                  for (final m in machines)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 8),
                      child: Builder(
                        builder: (_) {
                          final status = ref.watch(linkProvider(m.id)).status;
                          return ShareMachineRow(
                            key: ValueKey('share-machine-${m.id}'),
                            label: labels[m.id] ?? m.displayName,
                            status: status,
                            selected: m.id == machineId,
                            onTap: status == LinkStatus.ready
                                ? () => _pickMachine(m.id)
                                : null,
                          );
                        },
                      ),
                    ),
                  if (machineId != null) ...[
                    const SizedBox(height: 12),
                    Text(
                      l.sharePane,
                      style: TextStyle(
                        fontSize: 13,
                        fontWeight: FontWeight.w700,
                        color: c.inkMuted,
                      ),
                    ),
                    const SizedBox(height: 8),
                    if (panes.isEmpty)
                      Text(l.shareNoPane, style: TextStyle(color: c.inkMuted)),
                    for (final item in panes)
                      Padding(
                        padding: const EdgeInsets.only(bottom: 8),
                        child: PaneRow(
                          pane: item.$2,
                          selected: item.$2.key == _paneKey,
                          onTap: () => setState(() => _paneKey = item.$2.key),
                        ),
                      ),
                  ],
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 12),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    l.shareHint,
                    style: TextStyle(fontSize: 12, color: c.inkMuted),
                  ),
                  const SizedBox(height: 8),
                  OrreryButton(
                    key: const ValueKey('share-insert'),
                    label: l.shareInsert,
                    icon: Icons.input_rounded,
                    busy: _busy,
                    onPressed: chosen == null || machineId == null
                        ? null
                        : () => _insert(machineId, chosen!.$1, chosen.$2),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
