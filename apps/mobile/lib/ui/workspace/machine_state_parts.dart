import 'package:flutter/material.dart';

import '../../l10n/app_localizations.dart';
import '../kit/kit.dart';
import '../model/machine_state_model.dart';
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';

class StateSkeleton extends StatelessWidget {
  const StateSkeleton({super.key});

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: Shimmer(
      child: LayoutBuilder(
        builder: (context, box) => Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (final f in const [0.5, 0.8, 0.65]) ...[
              SkeletonBlock(width: box.maxWidth * f, height: 14),
              const SizedBox(height: 10),
            ],
          ],
        ),
      ),
    ),
  );
}

class SyncBadge extends StatelessWidget {
  const SyncBadge({super.key, required this.project});

  final ProjectState project;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final ahead = project.ahead;
    final behind = project.behind;
    Widget part(IconData icon, int value, Color color, String label) =>
        Semantics(
          label: label,
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(icon, size: 14, color: color),
              const SizedBox(width: 2),
              Text(
                '$value',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  color: color,
                ),
              ),
            ],
          ),
        );
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (ahead != null)
          part(Icons.arrow_upward_rounded, ahead, c.diffAdd, l.msAhead(ahead)),
        if (ahead != null && behind != null) const SizedBox(width: 8),
        if (behind != null)
          part(
            Icons.arrow_downward_rounded,
            behind,
            c.waiting,
            l.msBehind(behind),
          ),
      ],
    );
  }
}

class ProjectRow extends StatelessWidget {
  const ProjectRow({
    super.key,
    required this.project,
    required this.canSend,
    required this.sending,
    required this.onHandoff,
  });

  final ProjectState project;
  final bool canSend;
  final bool sending;
  final VoidCallback onHandoff;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final handoff = project.handoff;
    final muted = TextStyle(fontSize: 12, color: c.inkMuted);
    return Padding(
      padding: const EdgeInsets.only(top: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.folder_outlined, size: 16, color: c.inkMuted),
              const SizedBox(width: 6),
              Flexible(
                child: Text(
                  project.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontWeight: FontWeight.w600, color: c.ink),
                ),
              ),
              if (project.branch != null) ...[
                const SizedBox(width: 8),
                Icon(Icons.call_split_rounded, size: 14, color: c.inkMuted),
                const SizedBox(width: 2),
                Flexible(
                  child: Text(
                    project.branch!,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: muted,
                  ),
                ),
              ],
              if (project.hasSync) ...[
                const SizedBox(width: 8),
                SyncBadge(project: project),
              ],
            ],
          ),
          if (handoff != null)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Row(
                children: [
                  Icon(Icons.description_outlined, size: 14, color: c.inkMuted),
                  const SizedBox(width: 4),
                  Expanded(
                    child: Text(
                      l.msHandoffLine(
                        handoff.name,
                        shortElapsed(l, DateTime.now().difference(handoff.at)),
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: muted,
                    ),
                  ),
                ],
              ),
            ),
          if (project.pipeline > 0)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Row(
                children: [
                  Icon(Icons.timeline_rounded, size: 14, color: c.waiting),
                  const SizedBox(width: 4),
                  Text(
                    l.msPipeline(project.pipeline),
                    style: TextStyle(fontSize: 12, color: c.waiting),
                  ),
                ],
              ),
            ),
          if (project.canHandoff)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: Align(
                alignment: Alignment.centerLeft,
                child: OrreryButton(
                  key: ValueKey('handoff-${project.name}'),
                  label: l.msOpenHandoff,
                  icon: Icons.input_rounded,
                  kind: ButtonKind.secondary,
                  expand: false,
                  busy: sending,
                  onPressed: canSend && !sending ? onHandoff : null,
                ),
              ),
            ),
          if (project.canHandoff && !canSend)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Row(
                children: [
                  Icon(Icons.lock_outline_rounded, size: 14, color: c.inkMuted),
                  const SizedBox(width: 4),
                  Expanded(child: Text(l.msNeedFull, style: muted)),
                ],
              ),
            ),
        ],
      ),
    );
  }
}

Future<String?> pickHandoffPane(
  BuildContext context,
  AppLocalizations l,
  List<HandoffTarget> targets,
) => showOrrerySheet<String>(
  context,
  builder: (_) => SafeArea(
    child: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 16, 20, 8),
          child: Text(
            l.msPickPane,
            style: Theme.of(context).textTheme.titleMedium,
          ),
        ),
        Flexible(
          child: ListView(
            shrinkWrap: true,
            children: [
              for (final t in targets)
                ListTile(
                  key: ValueKey('handoff-pane-${t.paneKey}'),
                  leading: const Icon(Icons.terminal_rounded),
                  title: Text(
                    t.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  onTap: () => Navigator.of(context).pop(t.paneKey),
                ),
            ],
          ),
        ),
        const SizedBox(height: 8),
      ],
    ),
  ),
);
