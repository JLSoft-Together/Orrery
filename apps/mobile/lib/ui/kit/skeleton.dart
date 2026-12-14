import 'package:flutter/material.dart';

import 'shimmer.dart';

class SkeletonLines extends StatelessWidget {
  const SkeletonLines({
    super.key,
    this.count = 9,
    this.lineHeight = 12,
    this.gap = 12,
    this.padding = const EdgeInsets.all(16),
  });

  static const List<double> _fractions = [0.92, 0.7, 0.84, 0.46, 0.78, 0.6];

  final int count;
  final double lineHeight;
  final double gap;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) {
    return ExcludeSemantics(
      child: Shimmer(
        child: Padding(
          padding: padding,
          child: LayoutBuilder(
            builder: (context, box) {
              final rows =
                  (box.maxHeight.isFinite
                          ? ((box.maxHeight - 32) / (lineHeight + gap)).floor()
                          : count)
                      .clamp(1, count);
              return Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  for (var i = 0; i < rows; i++) ...[
                    SkeletonBlock(
                      width: box.maxWidth * _fractions[i % _fractions.length],
                      height: lineHeight,
                      borderRadius: BorderRadius.circular(lineHeight / 3),
                    ),
                    SizedBox(height: gap),
                  ],
                ],
              );
            },
          ),
        ),
      ),
    );
  }
}

class SkeletonRows extends StatelessWidget {
  const SkeletonRows({
    super.key,
    this.count = 5,
    this.rowHeight = 72,
    this.padding = const EdgeInsets.all(16),
  });

  final int count;
  final double rowHeight;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) {
    return ExcludeSemantics(
      child: Shimmer(
        child: Padding(
          padding: padding,
          child: LayoutBuilder(
            builder: (context, box) {
              final rows =
                  (box.maxHeight.isFinite
                          ? ((box.maxHeight - 32) / (rowHeight + 12)).floor()
                          : count)
                      .clamp(1, count);
              return Column(
                children: [
                  for (var i = 0; i < rows; i++) ...[
                    SkeletonBlock(
                      width: double.infinity,
                      height: rowHeight,
                      borderRadius: BorderRadius.circular(14),
                    ),
                    const SizedBox(height: 12),
                  ],
                ],
              );
            },
          ),
        ),
      ),
    );
  }
}
