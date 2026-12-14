import 'package:flutter/material.dart';

import '../theme/orrery_colors.dart';
import '../widgets/common.dart';
import 'diff_model.dart';
import 'review_model.dart';
import 'viewer_models.dart' show monoFallback;

export 'diff_model.dart';

typedef DiffLineTap = void Function(DiffLine line, LineRef ref);

class DiffView extends StatefulWidget {
  const DiffView({super.key, required this.text, this.comments, this.onLine});

  final String text;
  final Map<String, ReviewComment>? comments;
  final DiffLineTap? onLine;

  @override
  State<DiffView> createState() => _DiffViewState();
}

class _DiffViewState extends State<DiffView> {
  late List<DiffLine> _lines = parseDiff(widget.text);
  final Set<int> _open = {};
  final Set<int> _openHunks = {};

  @override
  void didUpdateWidget(DiffView old) {
    super.didUpdateWidget(old);
    if (old.text != widget.text) {
      _lines = parseDiff(widget.text);
      _open.clear();
      _openHunks.clear();
    }
  }

  Widget _foldBar(BuildContext context, String label, VoidCallback onTap) {
    const c = OrreryColors.dark;
    return Semantics(
      button: true,
      label: label,
      excludeSemantics: true,
      child: InkWell(
        onTap: onTap,
        child: Container(
          height: 44,
          alignment: Alignment.center,
          color: c.info.withValues(alpha: 0.12),
          child: Text(
            label,
            style: TextStyle(
              fontSize: 12,
              color: c.inkMuted,
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final rows = rowsFor(_lines, _open, _openHunks);
    const c = OrreryColors.dark;
    final l = context.l10n;
    final mono = TextStyle(
      fontFamily: 'monospace',
      fontFamilyFallback: monoFallback,
      fontSize: 12.5,
      height: 1.35,
      color: c.wellInk,
    );
    return ColoredBox(
      color: c.well,
      child: ListView.builder(
        key: const ValueKey('diff-list'),
        padding: const EdgeInsets.only(bottom: 32),
        itemCount: rows.length,
        itemBuilder: (context, index) {
          final row = rows[index];
          if (row is FoldRow) {
            return _foldBar(
              context,
              l.vUnchangedLines(row.count),
              () => setState(() => _open.add(row.start)),
            );
          }
          if (row is HunkFoldRow) {
            return _foldBar(
              context,
              l.reviewHunkShow(row.count),
              () => setState(() => _openHunks.add(row.start)),
            );
          }
          final line = (row as LineRow).line;
          if (line.kind == DiffKind.hunk) {
            return Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
              color: c.info.withValues(alpha: 0.14),
              child: Text(
                line.text,
                style: mono.copyWith(color: c.inkMuted, fontSize: 12),
              ),
            );
          }
          final add = line.kind == DiffKind.add;
          final del = line.kind == DiffKind.del;
          final tint = add
              ? c.diffAdd.withValues(alpha: 0.18)
              : del
              ? c.diffDel.withValues(alpha: 0.2)
              : null;
          final sign = add ? '+' : (del ? '−' : ' ');
          final accent = add
              ? c.diffAdd
              : del
              ? c.diffDel
              : c.wellInk.withValues(alpha: 0.5);
          final ref = lineRef(line);
          final comment = ref == null ? null : widget.comments?[ref.key];
          final tap = widget.onLine;
          final body = Container(
            color: tint,
            padding: const EdgeInsets.symmetric(vertical: 1),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    SizedBox(
                      width: 44,
                      child: Text(
                        '${line.newNo ?? line.oldNo ?? ''}',
                        textAlign: TextAlign.right,
                        style: mono.copyWith(fontSize: 11, color: accent),
                      ),
                    ),
                    SizedBox(
                      width: 18,
                      child: Text(
                        sign,
                        textAlign: TextAlign.center,
                        style: mono.copyWith(
                          color: accent,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ),
                    Expanded(child: Text(line.text, style: mono)),
                    if (comment != null)
                      Padding(
                        padding: const EdgeInsets.only(left: 4, right: 8),
                        child: Icon(
                          Icons.chat_bubble_rounded,
                          key: ValueKey('review-mark-${ref!.key}'),
                          size: 14,
                          color: c.info,
                          semanticLabel: l.reviewHasComment,
                        ),
                      ),
                  ],
                ),
                if (comment != null)
                  Container(
                    margin: const EdgeInsets.fromLTRB(62, 2, 8, 4),
                    padding: const EdgeInsets.symmetric(
                      horizontal: 8,
                      vertical: 4,
                    ),
                    decoration: BoxDecoration(
                      color: c.info.withValues(alpha: 0.16),
                      borderRadius: BorderRadius.circular(6),
                    ),
                    child: Text(
                      comment.text,
                      style: TextStyle(fontSize: 12.5, color: c.wellInk),
                    ),
                  ),
              ],
            ),
          );
          if (tap == null || ref == null) return body;
          return InkWell(
            key: ValueKey('diff-line-${ref.key}'),
            onTap: () => tap(line, ref),
            child: body,
          );
        },
      ),
    );
  }
}
