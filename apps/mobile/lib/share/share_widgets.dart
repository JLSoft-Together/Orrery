import 'package:flutter/material.dart';

import '../remote/link_state.dart';
import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import 'share_model.dart';

class SharePreview extends StatelessWidget {
  const SharePreview({super.key, required this.content, required this.plan});

  final SharedContent content;
  final SharePlan plan;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final bytes = content.bytes;
    final Widget body;
    if (content.kind == ShareKind.image && bytes != null) {
      body = ClipRRect(
        borderRadius: context.shape.controlRadius,
        child: Image.memory(
          bytes,
          height: 160,
          fit: BoxFit.contain,
          cacheWidth: 640,
          semanticLabel: l.shareImage,
        ),
      );
    } else {
      body = Text(
        plan.text,
        maxLines: 10,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(fontSize: 13, height: 1.4, color: c.ink),
      );
    }
    return Semantics(
      container: true,
      label: l.sharePreview,
      child: Container(
        key: const ValueKey('share-preview'),
        width: double.infinity,
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: c.surface,
          borderRadius: context.shape.cardRadius,
          border: Border.all(color: c.line),
        ),
        child: body,
      ),
    );
  }
}

class ShareNotice extends StatelessWidget {
  const ShareNotice({super.key, required this.icon, required this.text});

  final IconData icon;
  final String text;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    return Padding(
      padding: const EdgeInsets.only(top: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 18, color: c.waiting),
          const SizedBox(width: 8),
          Expanded(
            child: Text(text, style: TextStyle(fontSize: 13, color: c.ink)),
          ),
        ],
      ),
    );
  }
}

class ShareSecretSwitch extends StatelessWidget {
  const ShareSecretSwitch({
    super.key,
    required this.count,
    required this.value,
    required this.onChanged,
  });

  final int count;
  final bool value;
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    return Container(
      margin: const EdgeInsets.only(top: 8),
      padding: const EdgeInsets.fromLTRB(12, 4, 4, 4),
      decoration: BoxDecoration(
        color: c.waiting.withValues(alpha: 0.12),
        borderRadius: context.shape.cardRadius,
        border: Border.all(color: c.waiting),
      ),
      child: ConstrainedBox(
        constraints: const BoxConstraints(minHeight: 48),
        child: Row(
          children: [
            Icon(Icons.shield_outlined, size: 20, color: c.waiting),
            const SizedBox(width: 8),
            Expanded(
              child: Text(
                l.shareSecretFound(count),
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w600,
                  color: c.ink,
                ),
              ),
            ),
            Text(l.shareSecretDrop, style: TextStyle(color: c.inkMuted)),
            Switch(
              key: const ValueKey('share-drop-secrets'),
              value: value,
              onChanged: onChanged,
            ),
          ],
        ),
      ),
    );
  }
}

class ShareMachineRow extends StatelessWidget {
  const ShareMachineRow({
    super.key,
    required this.label,
    required this.status,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final LinkStatus status;
  final bool selected;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final l = context.l10n;
    final ready = status == LinkStatus.ready;
    final connecting =
        status == LinkStatus.idle ||
        status == LinkStatus.discovering ||
        status == LinkStatus.handshaking ||
        status == LinkStatus.reconnecting;
    return Semantics(
      button: true,
      selected: selected,
      enabled: onTap != null,
      label: label,
      child: InkWell(
        onTap: onTap,
        borderRadius: context.shape.cardRadius,
        child: AnimatedContainer(
          duration: motion(context),
          constraints: const BoxConstraints(minHeight: 56),
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
          decoration: BoxDecoration(
            color: c.surface,
            borderRadius: context.shape.cardRadius,
            border: Border.all(color: selected ? c.accent : c.line),
          ),
          child: Row(
            children: [
              Icon(
                Icons.computer_rounded,
                size: 22,
                color: ready ? c.accent : c.inkFaint,
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 15,
                    fontWeight: FontWeight.w600,
                    color: ready ? c.ink : c.inkMuted,
                  ),
                ),
              ),
              if (!ready)
                OrreryChip(
                  tone: connecting ? ChipTone.waiting : ChipTone.idle,
                  icon: connecting
                      ? Icons.sync_rounded
                      : Icons.cloud_off_rounded,
                  label: connecting ? l.shareConnecting : l.shareOffline,
                  dense: true,
                ),
            ],
          ),
        ),
      ),
    );
  }
}
