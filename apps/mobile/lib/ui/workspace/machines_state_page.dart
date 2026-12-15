import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/link_state.dart';
import '../../remote/protocol.dart';
import '../../remote/providers.dart';
import '../../remote/role_provider.dart';
import '../commands.dart';
import '../kit/kit.dart';
import '../model/machine_state_model.dart';
import '../multi_machine_providers.dart';
import '../theme/orrery_shape.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import '../widgets/link_widgets.dart';
import '../pipeline/pipeline_page.dart';
import 'machine_state_parts.dart';
import 'machine_switch.dart';

class MachinesStatePage extends ConsumerStatefulWidget {
  const MachinesStatePage({super.key});

  @override
  ConsumerState<MachinesStatePage> createState() => _MachinesStatePageState();
}

class _MachinesStatePageState extends ConsumerState<MachinesStatePage> {
  final ValueNotifier<int> _tick = ValueNotifier(0);

  @override
  void dispose() {
    _tick.dispose();
    super.dispose();
  }

  Future<void> _refresh() async {
    _tick.value++;
    await Future<void>.delayed(const Duration(milliseconds: 600));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final machines = [
      for (final m in ref.watch(machinesProvider))
        if (!m.revoked) m,
    ];
    final labels = ref.watch(machineLabelsProvider);
    return Scaffold(
      appBar: AppBar(title: Text(l.msTitle)),
      body: machines.isEmpty
          ? EmptyState(title: l.msNoMachines)
          : RefreshIndicator(
              onRefresh: _refresh,
              child: ListView(
                physics: const AlwaysScrollableScrollPhysics(),
                padding: const EdgeInsets.all(16),
                children: [
                  for (final m in machines)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 12),
                      child: MachineStateCard(
                        key: ValueKey('state-card-${m.id}'),
                        machineId: m.id,
                        label: labels[m.id] ?? m.displayName,
                        tick: _tick,
                      ),
                    ),
                ],
              ),
            ),
    );
  }
}

class MachineStateCard extends ConsumerStatefulWidget {
  const MachineStateCard({
    super.key,
    required this.machineId,
    required this.label,
    required this.tick,
  });

  final String machineId;
  final String label;
  final ValueNotifier<int> tick;

  @override
  ConsumerState<MachineStateCard> createState() => _MachineStateCardState();
}

class _MachineStateCardState extends ConsumerState<MachineStateCard> {
  MachineState? _state;
  Object? _error;
  bool _loading = true;
  int _gen = 0;
  final Set<String> _sending = {};

  String get _id => widget.machineId;

  @override
  void initState() {
    super.initState();
    widget.tick.addListener(_load);
    unawaited(_load());
  }

  @override
  void dispose() {
    widget.tick.removeListener(_load);
    super.dispose();
  }

  Future<MachineState> _fetch() async {
    final reply = await ref
        .read(machineApiProvider(_id))
        .command('machine.state');
    final parsed = MachineState.fromReply(reply);
    if (parsed == null) throw const RemoteCommandException('invalid');
    return parsed;
  }

  bool get _ready => ref.read(linkProvider(_id)).status == LinkStatus.ready;

  Future<MachineState> _obtain() async {
    if (_ready) return _fetch();
    MachineState? got;
    Object? failure;
    var called = false;
    await ref
        .read(remoteHostProvider)
        .peek(
          _id,
          onFresh: () async {
            called = true;
            try {
              got = await _fetch();
            } on Object catch (e) {
              failure = e;
            }
          },
        );
    if (failure != null) throw failure!;
    if (got != null) return got!;
    if (!called && _ready) return _fetch();
    throw const RemoteCommandException('offline');
  }

  Future<void> _load() async {
    final gen = ++_gen;
    if (mounted) setState(() => _loading = true);
    try {
      final next = await _obtain();
      if (!mounted || gen != _gen) return;
      setState(() {
        _state = next;
        _error = null;
        _loading = false;
      });
    } on Object catch (e) {
      if (!mounted || gen != _gen) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  Map<String, String> _titles() => {
    for (final tab in ref.read(workspaceModelProvider(_id)).tabs)
      for (final p in tab.panes) p.key: p.title,
  };

  Future<void> _handoff(ProjectState project) async {
    final l = context.l10n;
    final handoff = project.handoff;
    if (handoff == null || project.agents.isEmpty) return;
    var paneKey = project.agents.first;
    if (project.agents.length > 1) {
      final picked = await pickHandoffPane(
        context,
        l,
        handoffTargets(project.agents, _titles()),
      );
      if (picked == null || !mounted) return;
      paneKey = picked;
    }
    setState(() => _sending.add(project.name));
    try {
      final reply = await ref.read(machineApiProvider(_id)).command(
        'ws.handoff',
        {'paneKey': paneKey, 'name': handoff.name},
      );
      if (!mounted) return;
      if (reply['cancelled'] == true) return;
      if (reply['confirm'] != null) {
        toast(context, l.vWaitConfirm);
      } else {
        toast(context, l.msPrefilled);
      }
    } on Object catch (e) {
      if (mounted) toast(context, errorText(l, e));
    } finally {
      if (mounted) setState(() => _sending.remove(project.name));
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final link = ref.watch(linkProvider(_id));
    final canSend = ref.watch(machineRoleProvider(_id)).canFull;
    final state = _state;
    return OrreryCard(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              StatusDot(status: link.status),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  widget.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              Text(
                linkLabel(context, link),
                style: TextStyle(fontSize: 12, color: c.inkMuted),
              ),
            ],
          ),
          if (state != null)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Row(
                children: [
                  Icon(Icons.view_agenda_outlined, size: 14, color: c.inkMuted),
                  const SizedBox(width: 4),
                  Text(
                    l.panesCount(state.panes),
                    key: const ValueKey('state-panes'),
                    style: TextStyle(fontSize: 12, color: c.inkMuted),
                  ),
                ],
              ),
            ),
          Align(
            alignment: Alignment.centerLeft,
            child: OrreryButton(
              key: ValueKey('state-pipeline-$_id'),
              label: l.pipTitle,
              icon: Icons.timeline_rounded,
              kind: ButtonKind.secondary,
              expand: false,
              onPressed: () => Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) => PipelinePage(machineId: _id),
                ),
              ),
            ),
          ),
          const SizedBox(height: 8),
          if (_loading && state == null)
            const StateSkeleton()
          else if (_error != null && state == null)
            Row(
              key: const ValueKey('state-error'),
              children: [
                Icon(Icons.error_outline_rounded, size: 18, color: c.error),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    errorText(l, _error!),
                    style: TextStyle(color: c.error),
                  ),
                ),
                TextButton(
                  key: const ValueKey('state-retry'),
                  onPressed: _load,
                  child: Text(l.retry),
                ),
              ],
            )
          else if (state != null) ...[
            if (state.projects.isEmpty)
              Text(l.msNoProjects, style: TextStyle(color: c.inkMuted)),
            for (final p in state.projects)
              ProjectRow(
                project: p,
                canSend: canSend,
                sending: _sending.contains(p.name),
                onHandoff: () => _handoff(p),
              ),
          ],
        ],
      ),
    );
  }
}
