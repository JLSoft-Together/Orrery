import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../chat/chat_nav.dart';
import '../commands.dart';
import '../run/crash_send.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import 'review_model.dart';
import 'review_state.dart';

Future<bool> sendReview(
  BuildContext context,
  WidgetRef ref, {
  required String machineId,
  required String root,
}) async {
  final l = context.l10n;
  final scope = (machineId, root);
  final draft = ref.read(reviewProvider(scope));
  if (draft.count == 0) return false;
  final model = ref.read(workspaceModelProvider(machineId));
  final panes = agentPanesFor(model, root);
  if (panes.isEmpty) {
    toast(context, l.runLogNoAgent);
    return false;
  }
  final target = panes.length == 1
      ? panes.first
      : await pickAgentPane(context, panes, l.reviewPickAgent);
  if (target == null || !context.mounted) return false;
  if (!chatFor(ref, machineId, target.$2)) {
    toast(context, l.reviewNoChat);
    return false;
  }
  final prompt = buildReviewPrompt(
    ref.read(reviewProvider(scope)).comments.values,
    head: l.reviewPromptHead,
  );
  ref.read(crashDraftProvider.notifier).put(target.$2.key, prompt.text);
  ref.read(reviewProvider(scope).notifier).clearSent(prompt.included);
  openSession(context, ref, machineId, target.$1, target.$2);
  toast(
    context,
    prompt.left > 0
        ? '${l.reviewNotSent} ${l.reviewLeft(prompt.left)}'
        : l.reviewNotSent,
  );
  return true;
}
