import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/home_groups.dart';
import '../../app/home_page.dart';
import '../../app/pair_page.dart';
import '../../remote/link_state.dart';
import '../../remote/machines.dart';
import '../../remote/providers.dart';
import '../kit/overlays.dart';
import '../theme/orrery_shape.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import '../workspace/workspace_page.dart';
import 'chat_sheets.dart';

List<Machine> switchableMachines(List<Machine> machines, Set<String> ready) =>
    groupMachines(machines, ready).primary.where((m) => !m.revoked).toList();

Future<void> showMachineSheet(
  BuildContext context,
  WidgetRef ref,
  String currentId,
) async {
  final l = context.l10n;
  final choice = await showOrrerySheet<String>(
    context,
    builder: (sheet) => Consumer(
      builder: (context, ref, _) {
        final machines = ref.watch(machinesProvider);
        final ready = <String>{
          for (final m in machines)
            if (ref.watch(linkProvider(m.id)).status == LinkStatus.ready) m.id,
        };
        final c = context.orrery;
        return SheetFrame(
          title: l.homeTitle,
          children: [
            for (final m in switchableMachines(machines, ready))
              SheetRow(
                key: ValueKey('machine-pick-${m.id}'),
                icon: Icon(
                  ready.contains(m.id) ? Icons.circle : Icons.circle_outlined,
                  size: 12,
                  color: ready.contains(m.id) ? c.done : c.waiting,
                ),
                label: m.displayName,
                trailing: m.id == currentId
                    ? Icon(Icons.check_rounded, color: c.accent)
                    : null,
                onTap: () => Navigator.pop(sheet, 'm:${m.id}'),
              ),
            SheetRow(
              key: const ValueKey('machine-pair'),
              icon: const Icon(Icons.qr_code_scanner_rounded),
              label: l.pairMachine,
              onTap: () => Navigator.pop(sheet, 'pair'),
            ),
            SheetRow(
              key: const ValueKey('machine-manage'),
              icon: const Icon(Icons.tune_rounded),
              label: l.chatManageMachines,
              onTap: () => Navigator.pop(sheet, 'manage'),
            ),
          ],
        );
      },
    ),
  );
  if (choice == null || !context.mounted) return;
  final nav = Navigator.of(context);
  if (choice == 'pair') {
    await nav.push(MaterialPageRoute<void>(builder: (_) => const PairPage()));
  } else if (choice == 'manage') {
    await nav.push(
      MaterialPageRoute<void>(builder: (_) => const HomePage(manage: true)),
    );
  } else if (choice.startsWith('m:')) {
    final id = choice.substring(2);
    if (id == currentId) return;
    ref.read(activeMachineProvider.notifier).select(id);
    await nav.pushReplacement(
      MaterialPageRoute<void>(builder: (_) => WorkspacePage(machineId: id)),
    );
  }
}
