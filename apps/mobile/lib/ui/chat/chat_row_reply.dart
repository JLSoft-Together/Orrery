import 'dart:async';

import 'package:flutter/material.dart';

import '../../app/menu_action.dart';
import '../../remote/chat_protocol.dart';
import '../commands.dart' show errorText, toast;
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'chat_ask_parts.dart';
import 'chat_row_menu.dart';

typedef RowAnswer = Future<void> Function(RemoteMenu menu, RemoteMenuItem item);

class RowMenuReply extends StatefulWidget {
  const RowMenuReply({
    super.key,
    required this.plan,
    required this.enabled,
    required this.onAnswer,
    required this.onOpen,
    this.undo = menuActionUndo,
  });

  final RowMenuPlan plan;
  final bool enabled;
  final RowAnswer onAnswer;
  final VoidCallback onOpen;
  final Duration undo;

  @override
  State<RowMenuReply> createState() => _RowMenuReplyState();
}

class _RowMenuReplyState extends State<RowMenuReply> {
  RowChoice? _pending;
  String? _pendingSig;
  Timer? _timer;
  String? _sentLabel;
  String? _sentSig;
  bool _sending = false;

  @override
  void didUpdateWidget(RowMenuReply old) {
    super.didUpdateWidget(old);
    if (_pendingSig != null && _pendingSig != widget.plan.menu.sig) _cancel();
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  void _pick(RowChoice choice) {
    if (_pending != null || _sending) return;
    _timer?.cancel();
    setState(() {
      _pending = choice;
      _pendingSig = widget.plan.menu.sig;
    });
    _timer = Timer(widget.undo, _commit);
  }

  void _cancel() {
    _timer?.cancel();
    _timer = null;
    if (!mounted) return;
    setState(() {
      _pending = null;
      _pendingSig = null;
    });
  }

  Future<void> _commit() async {
    final choice = _pending;
    final menu = widget.plan.menu;
    if (choice == null || _pendingSig != menu.sig) return;
    setState(() => _sending = true);
    final l = context.l10n;
    try {
      await widget.onAnswer(menu, choice.item);
      if (!mounted) return;
      setState(() {
        _sentLabel = choice.label;
        _sentSig = menu.sig;
        _pending = null;
        _pendingSig = null;
        _sending = false;
      });
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        _pending = null;
        _pendingSig = null;
        _sending = false;
      });
      toast(
        context,
        isStaleMenuError(error) ? l.pushMenuStale : errorText(l, error),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final plan = widget.plan;
    if (_sentSig == plan.menu.sig && _sentLabel != null) {
      return SentLine(
        key: const ValueKey('row-reply-sent'),
        label: _sentLabel!,
      );
    }
    final pending = _pending;
    if (pending != null) {
      return PendingCard(
        label: pending.label,
        undo: widget.undo,
        busy: _sending,
        onUndo: _sending ? null : _cancel,
      );
    }
    if (!plan.inline) {
      return Align(
        alignment: Alignment.centerLeft,
        child: _RowPill(
          key: const ValueKey('row-reply-open'),
          label: context.l10n.chatReplyOpen,
          onTap: widget.onOpen,
        ),
      );
    }
    return Wrap(
      spacing: 8,
      runSpacing: 6,
      children: [
        for (final choice in plan.choices)
          _RowPill(
            key: ValueKey('row-reply-${choice.item.index}'),
            label: choice.label,
            onTap: widget.enabled ? () => _pick(choice) : null,
          ),
      ],
    );
  }
}

class _RowPill extends StatelessWidget {
  const _RowPill({super.key, required this.label, required this.onTap});

  final String label;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    return Material(
      color: c.control,
      shape: StadiumBorder(side: BorderSide(color: c.lineStrong)),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 40, minWidth: 64),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Center(
              widthFactor: 1,
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 14,
                  fontWeight: FontWeight.w600,
                  color: onTap == null ? c.inkFaint : c.ink,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
