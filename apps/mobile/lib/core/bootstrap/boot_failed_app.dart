import 'dart:async';

import 'package:flutter/material.dart';

class BootFailedTexts {
  const BootFailedTexts({
    this.title = 'Something went wrong',
    this.body = 'The app could not start. Please try again.',
    this.retry = 'Retry',
  });

  final String title;
  final String body;
  final String retry;
}

class BootFailedApp extends StatelessWidget {
  const BootFailedApp({
    super.key,
    required this.onRetry,
    this.texts = const BootFailedTexts(),
    this.theme,
  });

  final Future<void> Function() onRetry;
  final BootFailedTexts texts;
  final ThemeData? theme;

  @override
  Widget build(BuildContext context) => MaterialApp(
    debugShowCheckedModeBanner: false,
    theme: theme ?? ThemeData(useMaterial3: true),
    home: BootFailedScreen(onRetry: onRetry, texts: texts),
  );
}

class BootFailedScreen extends StatefulWidget {
  const BootFailedScreen({
    super.key,
    required this.onRetry,
    this.texts = const BootFailedTexts(),
  });

  final Future<void> Function() onRetry;
  final BootFailedTexts texts;

  @override
  State<BootFailedScreen> createState() => _BootFailedScreenState();
}

class _BootFailedScreenState extends State<BootFailedScreen> {
  bool _busy = false;

  Future<void> _retry() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await widget.onRetry();
    } on Object catch (e) {
      debugPrint('[boot] retry failed: $e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final t = widget.texts;
    final text = Theme.of(context).textTheme;
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 420),
            child: Padding(
              padding: const EdgeInsets.all(24),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    t.title,
                    style: text.headlineSmall,
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 12),
                  Text(
                    t.body,
                    style: text.bodyMedium,
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 24),
                  FilledButton(
                    key: const ValueKey('boot_retry'),
                    onPressed: _busy ? null : () => unawaited(_retry()),
                    child: _busy
                        ? const SizedBox.square(
                            dimension: 20,
                            child: CircularProgressIndicator(strokeWidth: 2),
                          )
                        : Text(t.retry),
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
