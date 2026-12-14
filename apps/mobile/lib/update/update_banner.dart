import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import 'update_controller.dart';
import 'update_tile.dart';

class UpdatePage extends StatelessWidget {
  const UpdatePage({super.key});

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: Text(context.l10n.updTitle)),
    body: ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
      children: const [UpdateTile()],
    ),
  );
}

class UpdateBanner extends ConsumerWidget {
  const UpdateBanner({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final s = ref.watch(updateProvider);
    if (!s.showBanner) return const SizedBox.shrink();
    final l = context.l10n;
    final c = context.orrery;
    final label = l.updAvailable(s.release!.version);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: OrreryCard(
        key: const ValueKey('upd-banner'),
        padding: const EdgeInsets.fromLTRB(14, 4, 4, 4),
        onTap: () => Navigator.of(context)
            .push(MaterialPageRoute<void>(builder: (_) => const UpdatePage())),
        child: Row(
          children: [
            Icon(Icons.system_update_rounded, size: 20, color: c.accentInk),
            const SizedBox(width: 12),
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Theme.of(context).textTheme.titleSmall,
              ),
            ),
            IconButton(
              key: const ValueKey('upd-banner-close'),
              tooltip: l.updDismiss,
              constraints: const BoxConstraints(minWidth: 44, minHeight: 44),
              onPressed: () => ref.read(updateProvider.notifier).dismiss(),
              icon: const Icon(Icons.close_rounded, size: 20),
            ),
          ],
        ),
      ),
    );
  }
}
