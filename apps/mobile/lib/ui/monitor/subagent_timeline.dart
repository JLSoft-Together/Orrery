import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/providers.dart';
import '../kit/kit.dart';
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'subagent_timeline_model.dart';

class SubagentTimelineStrip extends ConsumerStatefulWidget {
  const SubagentTimelineStrip({
    super.key,
    required this.machineId,
    required this.terminalId,
  });

  final String machineId;
  final String? terminalId;

  @override
  ConsumerState<SubagentTimelineStrip> createState() =>
      _SubagentTimelineStripState();
}

class _SubagentTimelineStripState extends ConsumerState<SubagentTimelineStrip> {
  bool _open = false;

  @override
  Widget build(BuildContext context) {
    final id = widget.terminalId;
    if (id == null) return const SizedBox.shrink();
    final snapshot = ref.watch(
      machineViewProvider(widget.machineId).select((v) => v.snapshot),
    );
    if (snapshot == null) {
      return const Padding(
        padding: EdgeInsets.fromLTRB(16, 8, 16, 8),
        child: SizedBox(
          height: 14,
          child: Shimmer(child: SkeletonBlock(height: 14)),
        ),
      );
    }
    final l = context.l10n;
    final c = context.orrery;
    final first = parseSubTimeline(
      snapshot,
      id,
      DateTime.now().millisecondsSinceEpoch,
    );
    if (first == null || first.bars.isEmpty) return const SizedBox.shrink();
    return Container(
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: c.line)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          InkWell(
            key: const ValueKey('timeline-toggle'),
            onTap: () => setState(() => _open = !_open),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Row(
                children: [
                  Icon(
                    Icons.stacked_bar_chart_rounded,
                    size: 16,
                    color: c.inkMuted,
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      '${l.stlTitle} (${first.bars.length})',
                      style: TextStyle(fontSize: 13, color: c.ink),
                    ),
                  ),
                  if (first.running > 0)
                    OrreryChip(
                      tone: ChipTone.working,
                      icon: Icons.autorenew_rounded,
                      label: '${first.running}',
                      dense: true,
                    ),
                  Icon(
                    _open
                        ? Icons.expand_less_rounded
                        : Icons.expand_more_rounded,
                    color: c.inkMuted,
                  ),
                ],
              ),
            ),
          ),
          if (_open)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 10),
              child: first.running > 0
                  ? Ticker1s(
                      builder: (context, now) => _Bars(
                        timeline:
                            parseSubTimeline(
                              snapshot,
                              id,
                              now.millisecondsSinceEpoch,
                            ) ??
                            first,
                      ),
                    )
                  : _Bars(timeline: first),
            ),
        ],
      ),
    );
  }
}

class _Bars extends StatelessWidget {
  const _Bars({required this.timeline});

  final SubTimeline timeline;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    return LayoutBuilder(
      builder: (context, box) {
        final track = box.maxWidth;
        return Column(
          key: const ValueKey('timeline-bars'),
          children: [
            for (final b in timeline.bars)
              Padding(
                padding: const EdgeInsets.only(bottom: 6),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Expanded(
                          child: Text(
                            '${'  ' * b.depth}${b.label}',
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(fontSize: 12, color: c.ink),
                          ),
                        ),
                        const SizedBox(width: 8),
                        Text(
                          shortElapsed(l, b.length),
                          style: TextStyle(fontSize: 11, color: c.inkMuted),
                        ),
                        const SizedBox(width: 6),
                        RailChip(state: b.rail, dense: true),
                      ],
                    ),
                    const SizedBox(height: 3),
                    SizedBox(
                      height: 8,
                      width: track,
                      child: Stack(
                        children: [
                          DecoratedBox(
                            decoration: BoxDecoration(
                              color: c.line,
                              borderRadius: BorderRadius.circular(4),
                            ),
                            child: const SizedBox.expand(),
                          ),
                          Positioned(
                            left: track * timeline.startFraction(b),
                            width: (track * timeline.widthFraction(b)).clamp(
                              4.0,
                              track,
                            ),
                            top: 0,
                            bottom: 0,
                            child: DecoratedBox(
                              decoration: BoxDecoration(
                                color: railLook(
                                  context,
                                  b.rail,
                                ).tone.resolve(context),
                                borderRadius: BorderRadius.circular(4),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
          ],
        );
      },
    );
  }
}
