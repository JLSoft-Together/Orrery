import 'package:flutter/material.dart';

import '../model/all_inbox.dart';
import '../theme/orrery_shape.dart';
import 'common.dart';

class ExpandableText extends StatefulWidget {
  const ExpandableText(this.text, {super.key, this.style, this.collapsedLines});

  final String text;
  final TextStyle? style;
  final int? collapsedLines;

  @override
  State<ExpandableText> createState() => _ExpandableTextState();
}

class _ExpandableTextState extends State<ExpandableText> {
  bool _open = false;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final long = isLongText(widget.text);
    final lines = widget.collapsedLines ?? 3;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        AnimatedSize(
          duration: motion(context),
          alignment: Alignment.topLeft,
          child: Text(
            widget.text,
            maxLines: _open || !long ? null : lines,
            overflow: _open || !long ? TextOverflow.visible : TextOverflow.fade,
            style: widget.style,
          ),
        ),
        if (long)
          InkWell(
            key: const ValueKey('expand-text'),
            onTap: () => setState(() => _open = !_open),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 6),
              child: Text(
                _open ? l.allInboxLess : l.allInboxMore,
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w600,
                  color: c.accentInk,
                ),
              ),
            ),
          ),
      ],
    );
  }
}
