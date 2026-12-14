import 'dart:async';
import 'dart:developer' as developer;
import 'dart:ui';

import 'package:flutter/material.dart';

import '../core/bootstrap/boot_errors.dart';
import '../core/bootstrap/boot_failed_app.dart';
import '../core/bootstrap/boot_retry.dart';
import '../l10n/app_localizations.dart';

abstract final class BootCaps {
  static const Duration rust = Duration(seconds: 10);
  static const Duration host = Duration(seconds: 10);
  static const Duration lock = Duration(seconds: 5);
  static const Duration push = Duration(seconds: 3);
  static const Duration launch = Duration(seconds: 3);
  static const Duration startHost = Duration(seconds: 60);
}

class BootStep {
  const BootStep(this.name, this.cap, this.run, {this.required = true});

  final String name;
  final Duration cap;
  final Future<void> Function() run;
  final bool required;
}

Future<String?> runBootSteps(List<BootStep> steps) async {
  for (final step in steps) {
    final ok = await runCapped(
      step.run,
      cap: step.cap,
      onError: (error, stack) => developer.log(
        'boot step ${step.name} failed: ${error.runtimeType}',
        name: 'orrery.boot',
        stackTrace: stack,
      ),
    );
    if (!ok && step.required) return step.name;
  }
  return null;
}

BootErrorRouter bootErrorRouter() => BootErrorRouter(
  sinks: [
    CallbackErrorSink(
      (error, stack, fatal, source) => developer.log(
        '${source.name} fatal=$fatal type=${error.runtimeType}',
        name: 'orrery.boot',
        stackTrace: stack,
      ),
    ),
  ],
);

ErrorHooksHandle installBootErrorHooks() => installErrorHooks(
  bootErrorRouter(),
  releaseErrorWidget: compactErrorWidget,
);

Widget compactErrorWidget(FlutterErrorDetails details) => Builder(
  builder: (context) {
    final scheme = Theme.of(context).colorScheme;
    return ColoredBox(
      color: scheme.surface,
      child: Center(
        child: Icon(
          Icons.error_outline_rounded,
          size: 20,
          color: scheme.onSurfaceVariant,
        ),
      ),
    );
  },
);

BootFailedTexts bootFailedTexts() {
  AppLocalizations l;
  try {
    l = lookupAppLocalizations(PlatformDispatcher.instance.locale);
  } on Object {
    l = lookupAppLocalizations(const Locale('en'));
  }
  return BootFailedTexts(
    title: l.bootFailedTitle,
    body: l.bootFailedBody,
    retry: l.bootRetry,
  );
}
