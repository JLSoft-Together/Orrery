import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../ui/kit/kit.dart';
import '../ui/multi_machine_providers.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import '../ui/workspace/all_inbox_page.dart';

class AllWaitingStrip extends ConsumerWidget {
  const AllWaitingStrip({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = ref.watch(allWaitingProvider);
    final c = context.orrery;
    return AnimatedSize(
      duration: motion(context),
      alignment: Alignment.topCenter,
      child: count == 0
          ? const SizedBox(width: double.infinity)
          : Padding(
              padding: const EdgeInsets.only(top: 8, bottom: 4),
              child: OrreryCard(
                key: const ValueKey('all-waiting-strip'),
                onTap: () => Navigator.of(context).push(
                  MaterialPageRoute<void>(builder: (_) => const AllInboxPage()),
                ),
                child: Row(
                  children: [
                    Icon(Icons.front_hand_outlined, color: c.waiting),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Text(
                        context.l10n.allWaitingStrip(count),
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                    ),
                    Icon(Icons.chevron_right_rounded, color: c.inkFaint),
                  ],
                ),
              ),
            ),
    );
  }
}
