import 'package:flutter/material.dart';

import '../theme/orrery_shape.dart';
import '../widgets/common.dart';

class Shimmer extends StatefulWidget {
  const Shimmer({super.key, required this.child, this.enabled = true});

  final Widget child;
  final bool enabled;

  @override
  State<Shimmer> createState() => _ShimmerState();
}

class _ShimmerState extends State<Shimmer> with SingleTickerProviderStateMixin {
  static const Duration _sweep = Duration(milliseconds: 1200);
  static const double _bandFraction = 0.5;

  late final AnimationController _controller = AnimationController(
    vsync: this,
    duration: _sweep,
  );

  bool _reduced = false;

  void _sync() {
    final shouldRun = widget.enabled && !_reduced;
    if (shouldRun) {
      if (!_controller.isAnimating) _controller.repeat();
    } else {
      _controller.stop();
      _controller.value = 0;
    }
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _reduced = reduceMotion(context);
    _sync();
  }

  @override
  void didUpdateWidget(Shimmer oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.enabled != widget.enabled) _sync();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.enabled || _reduced) return widget.child;
    final highlight = Theme.of(context).colorScheme.surface
        .withValues(alpha: 0.55);
    final clear = highlight.withValues(alpha: 0);
    return AnimatedBuilder(
      animation: _controller,
      builder: (context, child) {
        final t = _controller.value;
        return ShaderMask(
          blendMode: BlendMode.srcATop,
          shaderCallback: (bounds) {
            final band = bounds.width * _bandFraction;
            final left = -band + (bounds.width + band) * t;
            return LinearGradient(colors: [clear, highlight, clear])
                .createShader(Rect.fromLTWH(left, 0, band, bounds.height));
          },
          child: child,
        );
      },
      child: widget.child,
    );
  }
}

class SkeletonBlock extends StatelessWidget {
  const SkeletonBlock({
    super.key,
    this.width,
    this.height,
    this.borderRadius = const BorderRadius.all(Radius.circular(8)),
  });

  final double? width;
  final double? height;
  final BorderRadius borderRadius;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: width,
      height: height,
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: Color.alphaBlend(context.orrery.line, context.orrery.raised),
          borderRadius: borderRadius,
        ),
      ),
    );
  }
}
