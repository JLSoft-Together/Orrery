import 'dart:async';

import 'package:flutter/material.dart';

import '../l10n/app_localizations.dart';
import '../ui/commands.dart';
import '../ui/model/workspace_model.dart';
import 'stop_action.dart';

Future<bool> _askStop(BuildContext context, PaneInfo pane) async {
  final l = AppLocalizations.of(context);
  final ok = await showDialog<bool>(
    context: context,
    builder: (dialog) => AlertDialog(
      title: Text(l.stopConfirmTitle),
      content: Text(l.stopConfirmBody(pane.title)),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(dialog).pop(false),
          child: Text(l.cancel),
        ),
        FilledButton(
          onPressed: () => Navigator.of(dialog).pop(true),
          child: Text(l.stopConfirmAction),
        ),
      ],
    ),
  );
  return ok == true;
}

Future<void> showStopPrompt(
  BuildContext context, {
  required PaneInfo? pane,
  required bool Function() connected,
  required Future<void> Function() send,
  required Future<void> Function() onStopped,
  required String Function(AppLocalizations l, Object error) describeError,
}) async {
  final l = AppLocalizations.of(context);
  final result = await runStopAction(
    pane: pane,
    connected: connected,
    confirm: () => pane == null ? Future.value(false) : _askStop(context, pane),
    send: send,
  );
  if (!context.mounted) return;
  switch (result.outcome) {
    case StopOutcome.cancelled:
      return;
    case StopOutcome.offline:
      toast(context, l.stopOffline);
    case StopOutcome.notRunning:
      toast(context, l.stopNotRunning);
    case StopOutcome.failed:
      toast(context, describeError(l, result.error ?? 'internal'));
    case StopOutcome.sent:
      toast(context, l.chatStopped);
      unawaited(onStopped());
  }
}
