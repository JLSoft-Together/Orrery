import 'package:flutter/material.dart';

import '../../l10n/app_localizations.dart';
import '../kit/kit.dart';
import '../monitor/monitor_cards.dart' show monoStyle;
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'pipeline_model.dart';

String columnLabel(AppLocalizations l, PipelineColumn col) => switch (col) {
  PipelineColumn.waiting => l.pipColWaiting,
  PipelineColumn.running => l.pipColRunning,
  PipelineColumn.todo => l.pipColTodo,
  PipelineColumn.done => l.pipColDone,
};

ChipTone columnTone(PipelineCard card) {
  if (card.reason == ReasonKind.failed || card.reason == ReasonKind.blocked) {
    return ChipTone.error;
  }
  return switch (card.column) {
    PipelineColumn.waiting => ChipTone.waiting,
    PipelineColumn.running => ChipTone.working,
    PipelineColumn.todo => ChipTone.idle,
    PipelineColumn.done => ChipTone.done,
  };
}

IconData columnIcon(PipelineCard card) {
  if (card.reason == ReasonKind.failed || card.reason == ReasonKind.blocked) {
    return Icons.warning_amber_rounded;
  }
  return switch (card.column) {
    PipelineColumn.waiting => Icons.schedule_rounded,
    PipelineColumn.running => Icons.autorenew_rounded,
    PipelineColumn.todo => Icons.radio_button_unchecked_rounded,
    PipelineColumn.done => Icons.check_rounded,
  };
}

String? reasonText(AppLocalizations l, PipelineCard card) {
  final note = card.reasonNote ?? '';
  return switch (card.reason) {
    ReasonKind.gate => l.pipReasonGate(note),
    ReasonKind.failed =>
      note.isEmpty ? l.pipReasonFailedBare : l.pipReasonFailed(note),
    ReasonKind.stopped => l.pipReasonStopped,
    ReasonKind.agent => l.pipReasonAgent,
    ReasonKind.partial => l.pipReasonPartial,
    ReasonKind.blocked => l.pipReasonBlocked,
    null => null,
  };
}

class PipelineSkeleton extends StatelessWidget {
  const PipelineSkeleton({super.key});

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: Shimmer(
      child: LayoutBuilder(
        builder: (context, box) => Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (var i = 0; i < 4; i++) ...[
              SkeletonBlock(width: box.maxWidth, height: 76),
              const SizedBox(height: 12),
            ],
          ],
        ),
      ),
    ),
  );
}

class PipelineSummary extends StatelessWidget {
  const PipelineSummary({super.key, required this.done, required this.total});

  final int done;
  final int total;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            l.pipPhasesDone(done, total),
            key: const ValueKey('pipeline-summary'),
            style: TextStyle(fontSize: 13, color: c.inkMuted),
          ),
          const SizedBox(height: 6),
          ClipRRect(
            borderRadius: BorderRadius.circular(3),
            child: LinearProgressIndicator(
              value: total == 0 ? 0 : done / total,
              minHeight: 6,
              color: c.done,
              backgroundColor: c.line,
            ),
          ),
        ],
      ),
    );
  }
}

class PipelineCardView extends StatelessWidget {
  const PipelineCardView({
    super.key,
    required this.card,
    required this.canMerge,
    required this.merging,
    required this.onOpen,
    required this.onMerge,
  });

  final PipelineCard card;
  final bool canMerge;
  final bool merging;
  final VoidCallback? onOpen;
  final VoidCallback onMerge;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final reason = reasonText(l, card);
    final diff = card.diff;
    final muted = TextStyle(fontSize: 12, color: c.inkMuted);
    return OrreryCard(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  card.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              const SizedBox(width: 8),
              OrreryChip(
                tone: columnTone(card),
                icon: columnIcon(card),
                label: columnLabel(l, card.column),
                dense: true,
              ),
            ],
          ),
          const SizedBox(height: 2),
          Text(card.project, maxLines: 1, style: muted),
          if (reason != null)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: Text(
                reason,
                key: ValueKey('pipeline-reason-${card.id}'),
                style: TextStyle(
                  fontSize: 13,
                  color: columnTone(card).resolve(context),
                ),
              ),
            ),
          if (card.note != null && card.reason == null)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: Text(
                card.note!,
                maxLines: 3,
                overflow: TextOverflow.ellipsis,
                style: muted,
              ),
            ),
          if (diff != null && diff.files > 0)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: Text(
                l.pipDiffStat(diff.files, diff.added, diff.removed),
                style: monoStyle(context),
              ),
            ),
          if (onOpen != null || card.canMerge)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Wrap(
                spacing: 8,
                runSpacing: 4,
                children: [
                  if (onOpen != null)
                    OrreryButton(
                      key: ValueKey('pipeline-open-${card.id}'),
                      label: l.pipOpenPane,
                      icon: Icons.open_in_new_rounded,
                      kind: ButtonKind.secondary,
                      expand: false,
                      onPressed: onOpen,
                    ),
                  if (card.canMerge)
                    OrreryButton(
                      key: ValueKey('pipeline-merge-${card.id}'),
                      label: l.pipMerge,
                      icon: Icons.merge_rounded,
                      kind: ButtonKind.secondary,
                      expand: false,
                      busy: merging,
                      onPressed: canMerge && !merging ? onMerge : null,
                    ),
                ],
              ),
            ),
          if (card.canMerge && !canMerge)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Row(
                children: [
                  Icon(Icons.lock_outline_rounded, size: 14, color: c.inkMuted),
                  const SizedBox(width: 4),
                  Expanded(child: Text(l.pipNeedFull, style: muted)),
                ],
              ),
            ),
        ],
      ),
    );
  }
}
