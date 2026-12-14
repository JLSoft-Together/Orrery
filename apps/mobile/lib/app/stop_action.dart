import '../ui/model/workspace_model.dart';

enum StopOutcome { sent, cancelled, offline, notRunning, failed }

class StopResult {
  const StopResult(this.outcome, [this.error]);

  final StopOutcome outcome;
  final Object? error;
}

bool paneStoppable(PaneInfo? pane) =>
    pane != null &&
    (pane.rail == RailState.working || pane.rail == RailState.subagents);

Future<StopResult> runStopAction({
  required PaneInfo? pane,
  required bool Function() connected,
  required Future<bool> Function() confirm,
  required Future<void> Function() send,
}) async {
  if (!connected()) return const StopResult(StopOutcome.offline);
  if (!paneStoppable(pane)) return const StopResult(StopOutcome.notRunning);
  if (!await confirm()) return const StopResult(StopOutcome.cancelled);
  if (!connected()) return const StopResult(StopOutcome.offline);
  try {
    await send();
  } on Object catch (error) {
    return StopResult(StopOutcome.failed, error);
  }
  return const StopResult(StopOutcome.sent);
}
