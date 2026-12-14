import 'package:flutter/material.dart';

import '../theme/orrery_shape.dart';
import '../widgets/common.dart';

class ReadButton extends StatelessWidget {
  const ReadButton({super.key, required this.onPressed});

  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    return Semantics(
      button: true,
      label: l.readOpenHint,
      excludeSemantics: true,
      child: Material(
        color: c.surface.withValues(alpha: 0.92),
        shape: RoundedRectangleBorder(
          borderRadius: context.shape.controlRadius,
          side: BorderSide(color: c.lineStrong),
        ),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          key: const ValueKey('read-open'),
          onTap: onPressed,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minWidth: 44, minHeight: 44),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 10),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    Icons.chrome_reader_mode_outlined,
                    size: 18,
                    color: c.ink,
                  ),
                  const SizedBox(width: 6),
                  Text(
                    l.readOpen,
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.w600,
                      color: c.ink,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
