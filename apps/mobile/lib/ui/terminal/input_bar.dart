import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:xterm/xterm.dart';

import '../../security/danger_rules.dart';
import '../danger_guard.dart';
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'sticky_modifiers.dart';

class ExtraKeysRow extends StatelessWidget {
  const ExtraKeysRow({
    super.key,
    required this.terminal,
    required this.mods,
    required this.enabled,
    required this.onUse,
  });

  final Terminal terminal;
  final StickyModifiers mods;
  final bool enabled;
  final VoidCallback onUse;

  void _tap(TerminalKey key, {bool shift = false, bool ctrl = false}) {
    HapticFeedback.selectionClick();
    final (c, a) = mods.take();
    terminal.keyInput(key, shift: shift, ctrl: ctrl || c, alt: a);
    onUse();
  }

  void _mod(VoidCallback toggle) {
    HapticFeedback.selectionClick();
    toggle();
    onUse();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: mods,
      builder: (context, _) => _build(context),
    );
  }

  static const double _gap = 6;
  static const double _arrowGap = 4;
  static const double _side = 8;
  static const double _arrowWidth = 44;

  static double _widthOf(Object label) {
    if (label is! String) return 44;
    final w = (label.length * 8.4 + 14).ceilToDouble();
    return w < 44 ? 44 : w;
  }

  Widget _key(_Key k, {double? width}) {
    return SizedBox(
      width: width ?? _widthOf(k.label),
      child: _KeyButton(
        id: k.id,
        label: k.label,
        mod: k.mod,
        onTap: enabled ? k.action : null,
      ),
    );
  }

  Widget _build(BuildContext context) {
    final scrolling = <_Key>[
      _Key('Esc', 'esc', () => _tap(TerminalKey.escape)),
      _Key('Tab', 'tab', () => _tap(TerminalKey.tab)),
      _Key('Ctrl', 'ctrl', () => _mod(mods.toggleCtrl), mods.ctrl),
      _Key('Alt', 'alt', () => _mod(mods.toggleAlt), mods.alt),
      _Key('Shift+Tab', 'shift-tab', () => _tap(TerminalKey.tab, shift: true)),
      _Key('^C', 'ctrl-c', () => _tap(TerminalKey.keyC, ctrl: true)),
    ];
    final fixed = <_Key>[
      _Key(Icons.arrow_upward_rounded, 'up', () => _tap(TerminalKey.arrowUp)),
      _Key(
        Icons.arrow_downward_rounded,
        'down',
        () => _tap(TerminalKey.arrowDown),
      ),
      _Key(Icons.arrow_back_rounded, 'left', () => _tap(TerminalKey.arrowLeft)),
      _Key(
        Icons.arrow_forward_rounded,
        'right',
        () => _tap(TerminalKey.arrowRight),
      ),
      _Key(
        Icons.keyboard_return_rounded,
        'enter',
        () => _tap(TerminalKey.enter),
      ),
    ];
    final fixedWidth =
        fixed.length * _arrowWidth + (fixed.length - 1) * _arrowGap;
    final c = context.orrery;
    return SizedBox(
      height: 52,
      child: LayoutBuilder(
        builder: (context, box) {
          final total = scrolling.fold<double>(
            0,
            (sum, k) => sum + _widthOf(k.label),
          );
          final allWidth = total + (scrolling.length - 1) * _gap;
          final room = box.maxWidth - _side * 2 - fixedWidth;
          var listWidth = allWidth;
          var more = false;
          if (allWidth + _side > room) {
            more = true;
            final avail = room - 22;
            var count = 0;
            listWidth = 0;
            for (final k in scrolling) {
              final w = _widthOf(k.label) + (count > 0 ? _gap : 0);
              if (listWidth + w > avail) break;
              listWidth += w;
              count++;
            }
            if (count == 0) listWidth = _widthOf(scrolling.first.label);
          }
          return Padding(
            padding: const EdgeInsets.symmetric(horizontal: _side, vertical: 4),
            child: Row(
              children: [
                SizedBox(
                  width: listWidth,
                  child: SingleChildScrollView(
                    key: const ValueKey('keys-scroll'),
                    scrollDirection: Axis.horizontal,
                    child: Row(
                      children: [
                        for (var i = 0; i < scrolling.length; i++) ...[
                          if (i > 0) const SizedBox(width: _gap),
                          _key(scrolling[i]),
                        ],
                      ],
                    ),
                  ),
                ),
                if (more)
                  ExcludeSemantics(
                    child: SizedBox(
                      width: 22,
                      child: Icon(
                        Icons.chevron_right_rounded,
                        size: 18,
                        color: c.inkFaint,
                      ),
                    ),
                  ),
                const Spacer(),
                for (var i = 0; i < fixed.length; i++) ...[
                  if (i > 0) const SizedBox(width: _arrowGap),
                  _key(fixed[i], width: _arrowWidth),
                ],
              ],
            ),
          );
        },
      ),
    );
  }
}

class _Key {
  const _Key(this.label, this.id, this.action, [this.mod]);

  final Object label;
  final String id;
  final VoidCallback action;
  final ModState? mod;
}

class _KeyButton extends StatefulWidget {
  const _KeyButton({
    required this.id,
    required this.label,
    required this.onTap,
    this.mod,
  });

  final String id;
  final Object label;
  final VoidCallback? onTap;
  final ModState? mod;

  @override
  State<_KeyButton> createState() => _KeyButtonState();
}

class _KeyButtonState extends State<_KeyButton> {
  bool _down = false;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    final enabled = widget.onTap != null;
    final mod = widget.mod ?? ModState.off;
    final locked = enabled && mod == ModState.locked;
    final armed = enabled && mod != ModState.off;
    final fg = !enabled
        ? c.inkFaint
        : locked
        ? c.onAccent
        : armed
        ? c.accentInk
        : c.ink;
    final fill = locked
        ? c.accent
        : armed || _down
        ? c.accent.withValues(alpha: 0.14)
        : c.control;
    final edge = armed || _down
        ? c.accent.withValues(alpha: armed ? 0.9 : 0.5)
        : c.lineStrong;
    final label = widget.label;
    return Semantics(
      button: true,
      toggled: widget.mod == null ? null : armed,
      label: widget.id,
      child: AnimatedScale(
        scale: _down && !reduceMotion(context) ? 0.94 : 1,
        duration: const Duration(milliseconds: 90),
        child: AnimatedContainer(
          duration: motion(context, 150),
          curve: Curves.easeOut,
          decoration: BoxDecoration(
            color: fill,
            borderRadius: context.shape.controlRadius,
          ),
          foregroundDecoration: BoxDecoration(
            borderRadius: context.shape.controlRadius,
            border: Border.all(color: edge, width: armed ? 1.5 : 1),
          ),
          clipBehavior: Clip.antiAlias,
          child: Material(
            type: MaterialType.transparency,
            child: InkWell(
              key: ValueKey('key-${widget.id}'),
              onTap: widget.onTap,
              onHighlightChanged: (v) => setState(() => _down = v),
              child: ConstrainedBox(
                constraints: const BoxConstraints(minWidth: 44, minHeight: 44),
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 4),
                  child: Center(
                    child: label is IconData
                        ? Icon(label, size: 20, color: fg)
                        : FittedBox(
                            fit: BoxFit.scaleDown,
                            child: Text(
                              label as String,
                              maxLines: 1,
                              style: TextStyle(
                                fontFamily: 'OrreryMono',
                                fontSize: 14,
                                fontWeight: FontWeight.w600,
                                color: fg,
                              ),
                            ),
                          ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class InputBar extends StatefulWidget {
  const InputBar({
    super.key,
    required this.terminal,
    required this.enabled,
    required this.direct,
    required this.onToggleDirect,
    required this.onFocusChange,
    required this.onSent,
    this.danger = const DangerRules.none(),
  });

  final Terminal terminal;
  final bool enabled;
  final bool direct;
  final VoidCallback onToggleDirect;
  final ValueChanged<bool> onFocusChange;
  final VoidCallback onSent;
  final DangerRules danger;

  @override
  State<InputBar> createState() => _InputBarState();
}

class _InputBarState extends State<InputBar> {
  final TextEditingController _text = TextEditingController();
  final FocusNode _focus = FocusNode();
  bool _sending = false;

  @override
  void initState() {
    super.initState();
    _focus.addListener(() => widget.onFocusChange(_focus.hasFocus));
    _text.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _text.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    if (_sending) return;
    final value = _text.text;
    if (!widget.enabled || value.trim().isEmpty) return;
    _sending = true;
    try {
      final verdict = await confirmDanger(context, widget.danger, value);
      if (verdict == DangerVerdict.cancelled || !mounted || !widget.enabled) {
        return;
      }
      HapticFeedback.lightImpact();
      widget.terminal.paste(value);
      widget.terminal.keyInput(TerminalKey.enter);
      if (_text.text == value) _text.clear();
      widget.onSent();
    } finally {
      _sending = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final ready = widget.enabled && _text.text.trim().isNotEmpty;
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 0, 12, 10),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          IconButton(
            key: const ValueKey('direct-toggle'),
            tooltip: l.typeDirect,
            isSelected: widget.direct,
            onPressed: widget.enabled ? widget.onToggleDirect : null,
            icon: const Icon(Icons.keyboard_alt_outlined),
            selectedIcon: Icon(Icons.keyboard_alt_rounded, color: c.accentInk),
            style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
          ),
          Expanded(
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: c.control,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(color: c.lineStrong),
              ),
              child: TextField(
                key: const ValueKey('input'),
                controller: _text,
                focusNode: _focus,
                enabled: widget.enabled,
                minLines: 1,
                maxLines: 4,
                keyboardType: TextInputType.multiline,
                textInputAction: TextInputAction.newline,
                decoration: InputDecoration(
                  hintText: widget.enabled ? l.inputHint : l.inputOffline,
                  hintMaxLines: 1,
                  isDense: true,
                  filled: false,
                  border: InputBorder.none,
                  enabledBorder: InputBorder.none,
                  focusedBorder: InputBorder.none,
                  disabledBorder: InputBorder.none,
                  contentPadding: const EdgeInsets.symmetric(
                    horizontal: 18,
                    vertical: 13,
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(width: 8),
          AnimatedScale(
            scale: ready || reduceMotion(context) ? 1 : 0.92,
            duration: motion(context, 150),
            child: IconButton.filled(
              key: const ValueKey('send'),
              tooltip: l.send,
              onPressed: ready ? _send : null,
              icon: const Icon(Icons.send_rounded, size: 20),
              style: IconButton.styleFrom(
                minimumSize: const Size(48, 48),
                backgroundColor: c.accent,
                foregroundColor: c.onAccent,
                disabledBackgroundColor: c.accent.withValues(alpha: 0.4),
                disabledForegroundColor: c.onAccent.withValues(alpha: 0.8),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
