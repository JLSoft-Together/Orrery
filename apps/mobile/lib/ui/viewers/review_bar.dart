import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'review_send.dart';
import 'review_state.dart';

class ReviewBar extends ConsumerWidget {
  const ReviewBar({super.key, required this.machineId, required this.root});

  final String machineId;
  final String root;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = ref.watch(
      reviewProvider((machineId, root)).select((d) => d.count),
    );
    if (count == 0) return const SizedBox.shrink();
    final c = context.orrery;
    final l = context.l10n;
    return Material(
      color: c.surface,
      elevation: 2,
      child: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(16, 6, 12, 6),
          child: Row(
            children: [
              Icon(Icons.rate_review_outlined, size: 20, color: c.accent),
              const SizedBox(width: 8),
              Expanded(
                child: Semantics(
                  liveRegion: true,
                  child: Text(
                    l.reviewCount(count),
                    key: const ValueKey('review-count'),
                    style: TextStyle(
                      fontSize: 15,
                      fontWeight: FontWeight.w600,
                      color: c.ink,
                    ),
                  ),
                ),
              ),
              FilledButton(
                key: const ValueKey('review-send'),
                style: FilledButton.styleFrom(minimumSize: const Size(44, 44)),
                onPressed: () =>
                    sendReview(context, ref, machineId: machineId, root: root),
                child: Text(l.reviewSend),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
