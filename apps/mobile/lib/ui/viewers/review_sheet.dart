import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../media/media_providers.dart';
import '../chat/chat_media.dart';
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'review_model.dart';

class ReviewEdit {
  const ReviewEdit.save(this.text) : remove = false;
  const ReviewEdit.remove() : text = '', remove = true;

  final String text;
  final bool remove;
}

Future<ReviewEdit?> showReviewSheet(
  BuildContext context, {
  required String title,
  required String code,
  String initial = '',
}) {
  return showModalBottomSheet<ReviewEdit>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (sheet) =>
        _ReviewSheet(title: title, code: code, initial: initial),
  );
}

class _ReviewSheet extends ConsumerStatefulWidget {
  const _ReviewSheet({
    required this.title,
    required this.code,
    required this.initial,
  });

  final String title;
  final String code;
  final String initial;

  @override
  ConsumerState<_ReviewSheet> createState() => _ReviewSheetState();
}

class _ReviewSheetState extends ConsumerState<_ReviewSheet> {
  late final TextEditingController _text = TextEditingController(
    text: widget.initial,
  );

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  void _setText(String value) {
    final clipped = value.length > reviewCommentMax
        ? value.substring(0, reviewCommentMax)
        : value;
    _text.value = TextEditingValue(
      text: clipped,
      selection: TextSelection.collapsed(offset: clipped.length),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final dictation = ref.watch(dictationProvider);
    final editing = widget.initial.isNotEmpty;
    return Padding(
      padding: EdgeInsets.fromLTRB(
        16,
        0,
        16,
        12 + MediaQuery.viewInsetsOf(context).bottom,
      ),
      child: SafeArea(
        top: false,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              widget.title,
              style: TextStyle(
                fontSize: 17,
                fontWeight: FontWeight.w700,
                color: c.ink,
              ),
            ),
            const SizedBox(height: 6),
            Text(
              clipCode(widget.code),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontFamily: 'monospace',
                fontSize: 12.5,
                color: c.inkMuted,
              ),
            ),
            const SizedBox(height: 10),
            Row(
              crossAxisAlignment: CrossAxisAlignment.end,
              children: [
                Expanded(
                  child: TextField(
                    key: const ValueKey('review-input'),
                    controller: _text,
                    autofocus: true,
                    minLines: 1,
                    maxLines: 4,
                    maxLength: reviewCommentMax,
                    textInputAction: TextInputAction.newline,
                    onChanged: (_) => setState(() {}),
                    decoration: InputDecoration(hintText: l.reviewHint),
                  ),
                ),
                if (dictation != null) ...[
                  const SizedBox(width: 8),
                  Padding(
                    padding: const EdgeInsets.only(bottom: 22),
                    child: MicButton(
                      dictation: dictation,
                      enabled: true,
                      getText: () => _text.text,
                      setText: _setText,
                    ),
                  ),
                ],
              ],
            ),
            Wrap(
              alignment: WrapAlignment.end,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 4,
              children: [
                if (editing)
                  TextButton(
                    key: const ValueKey('review-remove'),
                    style: TextButton.styleFrom(
                      minimumSize: const Size(44, 44),
                      foregroundColor: Theme.of(context).colorScheme.error,
                    ),
                    onPressed: () =>
                        Navigator.of(context).pop(const ReviewEdit.remove()),
                    child: Text(l.reviewRemove),
                  ),
                TextButton(
                  style: TextButton.styleFrom(minimumSize: const Size(44, 44)),
                  onPressed: () => Navigator.of(context).pop(),
                  child: Text(l.cancel),
                ),
                FilledButton(
                  key: const ValueKey('review-save'),
                  style: FilledButton.styleFrom(
                    minimumSize: const Size(44, 44),
                  ),
                  onPressed: _text.text.trim().isEmpty
                      ? null
                      : () =>
                            Navigator.of(context)
                                .pop(ReviewEdit.save(_text.text.trim())),
                  child: Text(l.reviewSave),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
