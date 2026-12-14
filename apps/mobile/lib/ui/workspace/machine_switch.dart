import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/link_state.dart';
import '../../remote/providers.dart';
import '../kit/kit.dart';
import '../model/machine_switch_model.dart';
import '../multi_machine_providers.dart';
import '../theme/orrery_shape.dart';
import '../theme/orrery_theme.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import '../widgets/link_widgets.dart';
import 'machines_state_page.dart';
import 'workspace_page.dart';

Color statusDotColor(BuildContext context, LinkStatus status) {
  final colors = context.statusColors;
  return switch (status) {
    LinkStatus.ready => colors.done,
    LinkStatus.discovering ||
    LinkStatus.handshaking ||
    LinkStatus.reconnecting => colors.warning,
    LinkStatus.revoked || LinkStatus.protoTooOld => colors.failed,
    _ => colors.idle,
  };
}

void switchToMachine(BuildContext context, WidgetRef ref, String to) {
  if (!context.mounted) return;
  if (!ref.read(machinesProvider).any((m) => m.id == to && !m.revoked)) return;
  ref.read(activeMachineProvider.notifier).select(to);
  Navigator.of(context).pushReplacement(
    MaterialPageRoute<void>(builder: (_) => WorkspacePage(machineId: to)),
  );
}

class StatusDot extends StatelessWidget {
  const StatusDot({super.key, required this.status});

  final LinkStatus status;

  @override
  Widget build(BuildContext context) => DecoratedBox(
    decoration: BoxDecoration(
      color: statusDotColor(context, status),
      shape: BoxShape.circle,
    ),
    child: const SizedBox.square(dimension: 8),
  );
}

class WaitBadge extends StatelessWidget {
  const WaitBadge({super.key, required this.count});

  final int count;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: c.waiting.withValues(alpha: 0.18),
        borderRadius: BorderRadius.circular(999),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
        child: Text(
          count > 99 ? '99+' : '$count',
          style: TextStyle(
            fontSize: 11,
            fontWeight: FontWeight.w700,
            color: c.waiting,
          ),
        ),
      ),
    );
  }
}

class MachineSwitchChip extends ConsumerWidget {
  const MachineSwitchChip({super.key, required this.machineId});

  final String machineId;

  Future<void> _open(BuildContext context, WidgetRef ref) async {
    final picked = await showOrrerySheet<String>(
      context,
      builder: (_) => MachineSheet(machineId: machineId),
    );
    if (picked == null || picked == machineId || !context.mounted) return;
    switchToMachine(context, ref, picked);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final c = context.orrery;
    final rows = ref.watch(switchRowsProvider(machineId));
    final current = rows.where((r) => r.current).firstOrNull;
    final labels = ref.watch(machineLabelsProvider);
    final label = current?.label ?? labels[machineId] ?? '';
    final others = othersWaiting(rows);
    final status = current?.status ?? ref.watch(linkProvider(machineId)).status;
    return Tooltip(
      message: context.l10n.switchMachineTooltip,
      child: Material(
        color: c.raised,
        shape: const StadiumBorder(),
        child: InkWell(
          key: const ValueKey('machine-switch-chip'),
          customBorder: const StadiumBorder(),
          onTap: () => _open(context, ref),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(10, 6, 8, 6),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                StatusDot(status: status),
                const SizedBox(width: 8),
                Flexible(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 14,
                      fontWeight: FontWeight.w600,
                      color: c.ink,
                    ),
                  ),
                ),
                if (others > 0) ...[
                  const SizedBox(width: 6),
                  WaitBadge(
                    key: const ValueKey('machine-switch-others'),
                    count: others,
                  ),
                ],
                Icon(Icons.expand_more_rounded, size: 18, color: c.inkMuted),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class MachineSheet extends ConsumerWidget {
  const MachineSheet({super.key, required this.machineId});

  final String machineId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final c = context.orrery;
    final rows = ref.watch(switchRowsProvider(machineId));
    return SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(20, 16, 20, 8),
            child: Text(
              l.switchMachineTitle,
              style: Theme.of(context).textTheme.titleMedium,
            ),
          ),
          Flexible(
            child: ListView(
              shrinkWrap: true,
              children: [
                for (final row in rows)
                  ListTile(
                    key: ValueKey('machine-switch-${row.id}'),
                    selected: row.current,
                    leading: StatusDot(status: row.status),
                    title: Text(
                      row.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                    subtitle: Text(
                      row.current
                          ? l.switchMachineCurrent
                          : linkLabel(context, row.link),
                      style: TextStyle(color: c.inkMuted),
                    ),
                    trailing: row.waiting > 0
                        ? WaitBadge(count: row.waiting)
                        : null,
                    onTap: () => Navigator.of(context).pop(row.id),
                  ),
                const Divider(height: 1),
                ListTile(
                  key: const ValueKey('machine-switch-states'),
                  leading: const Icon(Icons.dashboard_outlined),
                  title: Text(l.msTitle),
                  onTap: () {
                    final nav = Navigator.of(context);
                    nav.pop();
                    nav.push(
                      MaterialPageRoute<void>(
                        builder: (_) => const MachinesStatePage(),
                      ),
                    );
                  },
                ),
              ],
            ),
          ),
          const SizedBox(height: 8),
        ],
      ),
    );
  }
}

class MachineSwipe extends ConsumerWidget {
  const MachineSwipe({super.key, required this.machineId, required this.child});

  final String machineId;
  final Widget child;

  @override
  Widget build(BuildContext context, WidgetRef ref) => GestureDetector(
    behavior: HitTestBehavior.translucent,
    onHorizontalDragEnd: (details) {
      final v = details.primaryVelocity ?? 0;
      if (v.abs() < 600) return;
      final ids = [
        for (final r in ref.read(switchRowsProvider(machineId))) r.id,
      ];
      final next = nextMachineId(ids, machineId, v < 0 ? 1 : -1);
      if (next != null) switchToMachine(context, ref, next);
    },
    child: child,
  );
}
