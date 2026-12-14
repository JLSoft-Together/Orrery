import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import 'update_controller.dart';
import 'update_panel.dart';

class UpdateTile extends ConsumerWidget {
  const UpdateTile({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final c = context.orrery;
    final s = ref.watch(updateProvider);
    final notifier = ref.read(updateProvider.notifier);
    final release = s.release;
    final status = switch (s.phase) {
      UpdatePhase.checking => l.updChecking,
      UpdatePhase.upToDate => l.updUpToDate,
      UpdatePhase.offline => l.updOffline,
      UpdatePhase.failed => l.updFailed,
      _ => null,
    };
    return OrreryCard(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (s.current.isNotEmpty)
            Text(
              l.updVersion(s.current),
              key: const ValueKey('upd-current'),
              style: Theme.of(context).textTheme.titleSmall,
            ),
          if (status != null)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Semantics(
                liveRegion: true,
                child: Text(
                  status,
                  key: const ValueKey('upd-note'),
                  style: TextStyle(
                    fontSize: 13,
                    color:
                        s.phase == UpdatePhase.failed ||
                            s.phase == UpdatePhase.offline
                        ? c.error
                        : c.inkMuted,
                  ),
                ),
              ),
            ),
          if (s.phase == UpdatePhase.available && release != null) ...[
            const SizedBox(height: 12),
            Text(
              l.updAvailable(release.version),
              key: const ValueKey('upd-available'),
              style: Theme.of(context).textTheme.titleMedium,
            ),
            if (release.notes.isNotEmpty)
              Padding(
                padding: const EdgeInsets.only(top: 6, bottom: 4),
                child: Text(
                  release.notes,
                  key: const ValueKey('upd-notes'),
                  style: TextStyle(fontSize: 13, color: c.inkMuted),
                ),
              ),
            const SizedBox(height: 8),
            UpdateInstallPanel(
              key: ValueKey('upd-panel-${release.version}'),
              release: release,
              onStarted: () => notifier.markInstalling(release),
            ),
          ],
          const SizedBox(height: 12),
          OrreryButton(
            key: const ValueKey('upd-check'),
            label: l.updCheck,
            icon: Icons.refresh_rounded,
            kind: ButtonKind.secondary,
            busy: s.checking,
            onPressed: s.checking ? null : notifier.checkNow,
          ),
        ],
      ),
    );
  }
}
