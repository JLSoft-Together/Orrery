import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/providers.dart';
import '../checklist/checklist_page.dart';
import '../model/workspace_model.dart' show baseName;
import '../testdev/test_dev_model.dart' show testDevCap;
import '../testdev/test_dev_page.dart';
import '../widgets/common.dart';
import '../workspace/machine_scope.dart';
import 'changes_page.dart';
import 'explorer_page.dart';
import 'log_page.dart';
import 'run_page.dart';

Future<void> showViewerMenu(
  BuildContext context,
  String machineId,
  String root,
) async {
  final l = context.l10n;
  final machineView = ProviderScope.containerOf(context)
      .read(machineViewProvider(machineId));
  final hasChecklist = machineView.hasCap('checklist');
  final hasTestDev = machineView.hasCap(testDevCap);
  final choice = await showModalBottomSheet<String>(
    context: context,
    builder: (sheet) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          ListTile(
            title: Text(
              baseName(root),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            subtitle: Text(root, maxLines: 1, overflow: TextOverflow.ellipsis),
          ),
          const Divider(height: 1),
          ListTile(
            key: const ValueKey('viewer-explorer'),
            leading: const Icon(Icons.folder_open_rounded),
            title: Text(l.vExplorer),
            onTap: () => Navigator.pop(sheet, 'explorer'),
          ),
          ListTile(
            key: const ValueKey('viewer-changes'),
            leading: const Icon(Icons.difference_outlined),
            title: Text(l.vChanges),
            onTap: () => Navigator.pop(sheet, 'changes'),
          ),
          ListTile(
            key: const ValueKey('viewer-log'),
            leading: const Icon(Icons.history_rounded),
            title: Text(l.vGitLog),
            onTap: () => Navigator.pop(sheet, 'log'),
          ),
          if (hasChecklist)
            ListTile(
              key: const ValueKey('viewer-checklist'),
              leading: const Icon(Icons.checklist_rounded),
              title: Text(l.vChecklist),
              onTap: () => Navigator.pop(sheet, 'checklist'),
            ),
          ListTile(
            key: const ValueKey('viewer-run'),
            leading: const Icon(Icons.play_circle_outline_rounded),
            title: Text(l.vRun),
            onTap: () => Navigator.pop(sheet, 'run'),
          ),
          if (hasTestDev)
            ListTile(
              key: const ValueKey('viewer-testdev'),
              leading: const Icon(Icons.phone_android_rounded),
              title: Text(l.qdTitle),
              onTap: () => Navigator.pop(sheet, 'testdev'),
            ),
        ],
      ),
    ),
  );
  if (choice == null || !context.mounted) return;
  final page = switch (choice) {
    'explorer' => ExplorerPage(machineId: machineId, root: root),
    'changes' => ChangesPage(machineId: machineId, root: root),
    'log' => LogPage(machineId: machineId, root: root),
    'checklist' => ChecklistPage(machineId: machineId, root: root),
    'testdev' => TestDevPage(machineId: machineId),
    _ => RunPage(machineId: machineId, root: root),
  };
  await Navigator.of(context).push(machineRoute<void>(machineId, (_) => page));
}
