import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/protocol.dart';
import '../kit/kit.dart' show ChipTone, OrreryChip;
import '../model/workspace_model.dart' show baseName;
import '../widgets/common.dart';
import 'async_panel.dart';
import 'diff_view.dart';
import 'review_bar.dart';
import 'review_model.dart';
import 'review_sheet.dart';
import 'review_state.dart';
import 'viewer_api.dart';

class DiffTitle extends StatelessWidget {
  const DiffTitle({super.key, required this.path});

  final String path;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          baseName(path),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
        ),
        if (path.contains('/'))
          Text(
            path.substring(0, path.lastIndexOf('/')),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              fontSize: 12,
              color: Theme.of(context).colorScheme.onSurfaceVariant,
            ),
          ),
      ],
    );
  }
}

class DiffPage extends ConsumerWidget {
  const DiffPage({
    super.key,
    required this.machineId,
    required this.path,
    required this.type,
    required this.fields,
    this.root,
  });

  final String machineId;
  final String path;
  final String type;
  final JsonMap fields;
  final String? root;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(
        titleSpacing: 0,
        title: DiffTitle(path: path),
        toolbarHeight: 60,
      ),
      body: Column(
        children: [
          Expanded(
            child: DiffPanel(
              machineId: machineId,
              path: path,
              type: type,
              fields: fields,
              root: root,
            ),
          ),
          if (root != null && type == 'git.diff')
            ReviewBar(machineId: machineId, root: root!),
        ],
      ),
    );
  }
}

class DiffPanel extends ConsumerWidget {
  const DiffPanel({
    super.key,
    required this.machineId,
    required this.path,
    required this.type,
    required this.fields,
    this.root,
  });

  final String machineId;
  final String path;
  final String type;
  final JsonMap fields;
  final String? root;

  bool get _review => root != null && type == 'git.diff';

  Future<void> _edit(
    BuildContext context,
    WidgetRef ref,
    DiffLine line,
    LineRef lineRef,
  ) async {
    final l = context.l10n;
    final notifier = ref.read(reviewProvider((machineId, root!)).notifier);
    final existing = ref
        .read(reviewProvider((machineId, root!)))
        .at(path, lineRef);
    final edit = await showReviewSheet(
      context,
      title: lineRef.old
          ? l.reviewOldLineTitle(lineRef.no)
          : l.reviewLineTitle(lineRef.no),
      code: line.text,
      initial: existing?.text ?? '',
    );
    if (edit == null) return;
    if (edit.remove) {
      notifier.remove(path, lineRef);
      return;
    }
    notifier.put(
      ReviewComment(
        path: path,
        old: lineRef.old,
        no: lineRef.no,
        code: line.text,
        text: edit.text,
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final api = ref.watch(viewerApiProvider(machineId));
    final draft = _review
        ? ref.watch(reviewProvider((machineId, root!)))
        : null;
    final comments = draft == null
        ? null
        : {
            for (final c in draft.comments.values)
              if (c.path == path) LineRef(c.old, c.no).key: c,
          };
    return AsyncPanel<JsonMap>(
      load: () => api.map(type, fields),
      events: root == null ? null : api.events,
      reloadOn: (event) =>
          root != null && changedUnder(event, 'git.changed', root!),
      builder: (context, data, reload) {
        if (data['binary'] == true) {
          return EmptyState(
            icon: Icons.image_not_supported_outlined,
            text: l.vDiffBinary,
          );
        }
        if (data['tooLarge'] == true) {
          return EmptyState(
            icon: Icons.unfold_more_rounded,
            text: l.vDiffTooLarge,
          );
        }
        final text = data['text'];
        if (text is! String || text.trim().isEmpty) {
          return EmptyState(
            icon: Icons.check_circle_outline_rounded,
            text: l.vDiffEmpty,
          );
        }
        final lines = parseDiff(text);
        final added = lines.where((e) => e.kind == DiffKind.add).length;
        final removed = lines.where((e) => e.kind == DiffKind.del).length;
        return Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
              child: Row(
                children: [
                  OrreryChip(
                    key: const ValueKey('diff-added'),
                    tone: ChipTone.done,
                    icon: Icons.add_rounded,
                    label: l.diffAdded(added),
                  ),
                  const SizedBox(width: 8),
                  OrreryChip(
                    key: const ValueKey('diff-removed'),
                    tone: ChipTone.error,
                    icon: Icons.remove_rounded,
                    label: l.diffRemoved(removed),
                  ),
                ],
              ),
            ),
            Expanded(
              child: DiffView(
                text: text,
                comments: comments,
                onLine: _review
                    ? (line, ref2) => _edit(context, ref, line, ref2)
                    : null,
              ),
            ),
          ],
        );
      },
    );
  }
}
