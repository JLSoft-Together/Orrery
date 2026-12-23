import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../kit/kit.dart';
import '../theme/orrery_shape.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import 'adopt_controller.dart';
import 'adopt_model.dart';

class ExternalTag extends StatelessWidget {
  const ExternalTag({super.key});

  @override
  Widget build(BuildContext context) => OrreryChip(
    key: const ValueKey('adopt-tag'),
    tone: ChipTone.info,
    label: context.l10n.adoptTag,
    icon: Icons.open_in_new_rounded,
    dense: true,
  );
}

class AdoptButton extends StatelessWidget {
  const AdoptButton({super.key, required this.terminalId, required this.onTap});

  final String terminalId;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => OrreryButton(
    key: ValueKey('adopt-btn-$terminalId'),
    label: context.l10n.adoptButton,
    icon: Icons.login_rounded,
    kind: ButtonKind.secondary,
    onPressed: onTap,
  );
}

Future<void> showAdoptSheet(
  BuildContext context,
  WidgetRef ref, {
  required String machineId,
  required String terminalId,
  required String title,
}) {
  final api = ref.read(machineApiProvider(machineId));
  final controller = AdoptController(
    invoke: (type, fields) async => adoptBody(await api.command(type, fields)),
    terminalId: terminalId,
    title: title,
  );
  controller.start();
  return showOrrerySheet<void>(
    context,
    builder: (_) => AdoptSheet(controller: controller),
  ).whenComplete(controller.dispose);
}

class AdoptSheet extends StatelessWidget {
  const AdoptSheet({super.key, required this.controller});

  final AdoptController controller;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) => _Body(controller: controller),
  );
}

class _Body extends StatelessWidget {
  const _Body({required this.controller});

  final AdoptController controller;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final phase = controller.phase;
    final offer = controller.offer;
    final stage = controller.flow?.stage;
    final (IconData icon, Color tone, String head, String? body) = switch (phase) {
      AdoptPhase.starting => (
        Icons.login_rounded,
        c.inkMuted,
        l.adoptButton,
        null,
      ),
      AdoptPhase.ask || AdoptPhase.confirming => (
        offer?.plan == AdoptPlan.asking
            ? Icons.help_outline_rounded
            : Icons.login_rounded,
        offer?.plan == AdoptPlan.asking ? c.waiting : c.accentInk,
        adoptPlanTitle(l, offer?.plan ?? AdoptPlan.idle),
        adoptPlanBody(l, offer?.plan ?? AdoptPlan.idle),
      ),
      AdoptPhase.waiting => (
        stage == AdoptStage.asking
            ? Icons.help_outline_rounded
            : Icons.hourglass_top_rounded,
        stage == AdoptStage.asking ? c.waiting : c.working,
        adoptStageText(l, stage ?? AdoptStage.waiting),
        stage == AdoptStage.asking ? l.adoptBodyAsking : l.adoptWaitingHint,
      ),
      AdoptPhase.opened => (
        Icons.check_circle_rounded,
        c.done,
        l.adoptStageOpen,
        l.adoptOpenedHint,
      ),
      AdoptPhase.failed => (
        Icons.error_outline_rounded,
        c.error,
        l.adoptStageFailed,
        adoptReasonText(l, controller.error),
      ),
      AdoptPhase.canceled => (
        Icons.cancel_outlined,
        c.inkMuted,
        l.adoptStageCanceled,
        null,
      ),
    };
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 8, 20, 16),
        child: QuietSize(
          alignment: Alignment.topCenter,
          child: Column(
            key: const ValueKey('adopt-sheet'),
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  Icon(icon, color: tone, size: 24),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      head,
                      key: const ValueKey('adopt-head'),
                      style: TextStyle(
                        fontSize: 17,
                        fontWeight: FontWeight.w600,
                        color: c.ink,
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                controller.shownTitle,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(fontSize: 14, color: c.inkMuted),
              ),
              const SizedBox(height: 12),
              if (phase == AdoptPhase.starting)
                Shimmer(
                  child: Column(
                    children: [
                      for (final w in const [1.0, 0.7])
                        Padding(
                          padding: const EdgeInsets.only(bottom: 8),
                          child: FractionallySizedBox(
                            widthFactor: w,
                            child: Container(
                              height: 14,
                              decoration: BoxDecoration(
                                color: c.raised,
                                borderRadius: BorderRadius.circular(6),
                              ),
                            ),
                          ),
                        ),
                    ],
                  ),
                )
              else if (body != null)
                Text(
                  body,
                  key: const ValueKey('adopt-body'),
                  style: TextStyle(fontSize: 15, height: 1.4, color: c.ink),
                ),
              if (phase == AdoptPhase.waiting && controller.error != null) ...[
                const SizedBox(height: 8),
                Text(
                  adoptReasonText(l, controller.error),
                  key: const ValueKey('adopt-note'),
                  style: TextStyle(fontSize: 13, color: c.error),
                ),
              ],
              const SizedBox(height: 16),
              _Actions(controller: controller),
            ],
          ),
        ),
      ),
    );
  }
}

class _Actions extends StatelessWidget {
  const _Actions({required this.controller});

  final AdoptController controller;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final phase = controller.phase;
    final close = OrreryButton(
      key: const ValueKey('adopt-close'),
      label: phase == AdoptPhase.waiting ? l.adoptHide : l.adoptClose,
      kind: ButtonKind.text,
      expand: false,
      onPressed: () => Navigator.of(context).maybePop(),
    );
    switch (phase) {
      case AdoptPhase.starting:
      case AdoptPhase.ask:
      case AdoptPhase.confirming:
        final plan = controller.offer?.plan ?? AdoptPlan.idle;
        return Row(
          mainAxisAlignment: MainAxisAlignment.end,
          children: [
            OrreryButton(
              key: const ValueKey('adopt-cancel'),
              label: l.adoptCancel,
              kind: ButtonKind.text,
              expand: false,
              onPressed: phase == AdoptPhase.confirming
                  ? null
                  : () {
                      controller.cancel();
                      Navigator.of(context).maybePop();
                    },
            ),
            const SizedBox(width: 8),
            Flexible(
              child: OrreryButton(
                key: const ValueKey('adopt-confirm'),
                label: adoptPlanConfirm(l, plan),
                busy: phase == AdoptPhase.confirming,
                onPressed: phase == AdoptPhase.ask ? controller.confirm : null,
              ),
            ),
          ],
        );
      case AdoptPhase.waiting:
        return Row(
          mainAxisAlignment: MainAxisAlignment.end,
          children: [
            close,
            const SizedBox(width: 8),
            Flexible(
              child: OrreryButton(
                key: const ValueKey('adopt-stop-wait'),
                label: l.adoptCancel,
                kind: ButtonKind.secondary,
                onPressed: controller.cancel,
              ),
            ),
          ],
        );
      case AdoptPhase.opened:
      case AdoptPhase.failed:
      case AdoptPhase.canceled:
        return Row(mainAxisAlignment: MainAxisAlignment.end, children: [close]);
    }
  }
}
