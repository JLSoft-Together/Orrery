import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:xterm/xterm.dart';

import 'terminal_fonts.dart';
import 'terminal_zoom.dart';

const EdgeInsets terminalPadding = EdgeInsets.symmetric(
  horizontal: 4,
  vertical: 2,
);

const double terminalMinFont = 1;
const double terminalMaxFont = 18;

Size terminalCell(double fontSize) {
  final painter = TextPainter(
    text: TextSpan(
      text: 'mmmmmmmmmm',
      style: orreryTerminalStyle(fontSize).toTextStyle(),
    ),
    textScaler: TextScaler.noScaling,
    textDirection: TextDirection.ltr,
  )..layout();
  final size = Size(painter.width / 10, painter.height);
  painter.dispose();
  return size;
}

double terminalFitFont(int cols, double width) {
  final room = width - terminalPadding.horizontal;
  if (cols < 1 || room <= 0) return terminalMinFont;
  const base = 12.0;
  var font = (base * room / (cols * terminalCell(base).width)).clamp(
    terminalMinFont,
    terminalMaxFont,
  );
  for (var i = 0; i < 4 && font > terminalMinFont; i++) {
    if (cols * terminalCell(font).width <= room) break;
    font = math.max(terminalMinFont, font * 0.98);
  }
  return font;
}

class TerminalSurface extends StatefulWidget {
  const TerminalSurface({
    super.key,
    required this.terminal,
    required this.controller,
    required this.direct,
    required this.deskCols,
    required this.deskRows,
    this.overlay,
    this.initialFont,
    this.onFontSaved,
  });

  final Terminal terminal;
  final TerminalController controller;
  final bool direct;
  final int deskCols;
  final int deskRows;
  final Widget? overlay;
  final double? initialFont;
  final ValueChanged<double?>? onFontSaved;

  @override
  State<TerminalSurface> createState() => _TerminalSurfaceState();
}

class _TerminalSurfaceState extends State<TerminalSurface> {
  final ScrollController _scroll = ScrollController();
  final ScrollController _hscroll = ScrollController();
  final FocusNode _focus = FocusNode();
  int _fitCols = 0;
  double _fitWidth = 0;
  double _fit = 12;
  double? _user;
  bool _touched = false;
  bool _pinching = false;
  double _baseFont = 12;
  double _baseSpan = 0;
  final Map<int, Offset> _pos = {};
  final Map<int, (Offset, Duration)> _downs = {};
  (Offset, Duration)? _lastTap;

  @override
  void initState() {
    super.initState();
    _user = widget.initialFont;
    _syncDesk();
  }

  void _syncDesk() {
    final terminal = widget.terminal;
    if (terminal.viewWidth != widget.deskCols ||
        terminal.viewHeight != widget.deskRows) {
      terminal.resize(widget.deskCols, widget.deskRows);
    }
  }

  @override
  void didUpdateWidget(TerminalSurface old) {
    super.didUpdateWidget(old);
    if (widget.initialFont != old.initialFont && !_touched) {
      _user = widget.initialFont;
    }
    if (widget.deskCols != old.deskCols || widget.deskRows != old.deskRows) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _syncDesk();
      });
    }
    if (widget.direct && !old.direct) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _focus.requestFocus();
      });
    }
    if (!widget.direct && old.direct) _focus.unfocus();
  }

  @override
  void dispose() {
    _scroll.dispose();
    _hscroll.dispose();
    _focus.dispose();
    super.dispose();
  }

  double _fitFor(double width) {
    if (_fitCols != widget.deskCols || _fitWidth != width) {
      _fitCols = widget.deskCols;
      _fitWidth = width;
      _fit = terminalFitFont(widget.deskCols, width);
    }
    return _fit;
  }

  double get _font {
    final user = _user;
    return user == null ? _fit : clampTerminalFont(user, _fit);
  }

  void _resetFont() {
    _touched = true;
    setState(() => _user = null);
    widget.onFontSaved?.call(null);
  }

  double _span() {
    final points = _pos.values.toList();
    return (points[0] - points[1]).distance;
  }

  void _pointerDown(PointerDownEvent event) {
    _downs[event.pointer] = (event.position, event.timeStamp);
    _pos[event.pointer] = event.position;
    if (_downs.length > 1) _lastTap = null;
    if (_pos.length == 2) {
      _baseFont = _font;
      _baseSpan = _span();
      setState(() => _pinching = true);
    }
  }

  void _pointerMove(PointerMoveEvent event) {
    if (!_pos.containsKey(event.pointer)) return;
    _pos[event.pointer] = event.position;
    if (!_pinching || _pos.length != 2) return;
    final next = pinchFont(_baseFont, _baseSpan, _span(), _fit);
    if ((next - _font).abs() < 0.05) return;
    _touched = true;
    setState(() => _user = next);
  }

  void _pointerEnd(int pointer) {
    _downs.remove(pointer);
    _pos.remove(pointer);
    if (_pinching && _pos.length < 2) {
      setState(() => _pinching = false);
      final user = _user;
      widget.onFontSaved?.call(
        user == null || user <= _fit + 0.05
            ? null
            : clampTerminalFont(user, _fit),
      );
    }
  }

  void _pointerUp(PointerUpEvent event) {
    final down = _downs[event.pointer];
    final wasMulti = _downs.length > 1 || _pinching;
    _pointerEnd(event.pointer);
    if (down == null || wasMulti || _downs.isNotEmpty) return;
    final (at, since) = down;
    final tap =
        (event.position - at).distance < 18 &&
        event.timeStamp - since < const Duration(milliseconds: 250);
    if (!tap) {
      _lastTap = null;
      return;
    }
    final last = _lastTap;
    if (last != null &&
        event.timeStamp - last.$2 < const Duration(milliseconds: 300) &&
        (event.position - last.$1).distance < 40) {
      _lastTap = null;
      if (_user != null) _resetFont();
      return;
    }
    _lastTap = (event.position, event.timeStamp);
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        _fitFor(constraints.maxWidth);
        final font = _font;
        final contentWidth =
            widget.deskCols * terminalCell(font).width +
            terminalPadding.horizontal;
        final wide = contentWidth > constraints.maxWidth + 0.5;
        Widget view = TerminalView(
          widget.terminal,
          controller: widget.controller,
          scrollController: _scroll,
          focusNode: _focus,
          autoResize: false,
          hardwareKeyboardOnly: !widget.direct,
          autofocus: false,
          textStyle: orreryTerminalStyle(font),
          textScaler: TextScaler.noScaling,
          padding: terminalPadding,
          deleteDetection: true,
          keyboardType: TextInputType.multiline,
        );
        if (wide) {
          view = SingleChildScrollView(
            key: const ValueKey('term-hscroll'),
            controller: _hscroll,
            scrollDirection: Axis.horizontal,
            physics: _pinching
                ? const NeverScrollableScrollPhysics()
                : const ClampingScrollPhysics(),
            child: SizedBox(
              width: contentWidth,
              height: constraints.maxHeight,
              child: view,
            ),
          );
        }
        return ClipRect(
          child: Stack(
            children: [
              Positioned.fill(
                child: ColoredBox(
                  color: const Color(0xFF14151A),
                  child: Listener(
                    onPointerDown: _pointerDown,
                    onPointerMove: _pointerMove,
                    onPointerUp: _pointerUp,
                    onPointerCancel: (e) => _pointerEnd(e.pointer),
                    child: SizedBox(
                      key: const ValueKey('term-zoom'),
                      width: constraints.maxWidth,
                      height: constraints.maxHeight,
                      child: view,
                    ),
                  ),
                ),
              ),
              if (widget.overlay != null)
                Positioned.fill(child: widget.overlay!),
            ],
          ),
        );
      },
    );
  }
}
