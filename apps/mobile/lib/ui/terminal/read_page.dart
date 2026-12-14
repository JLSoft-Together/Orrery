import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../theme/orrery_colors.dart';
import '../theme/orrery_shape.dart';
import '../widgets/common.dart';
import 'read_text.dart';

class ReadPage extends StatefulWidget {
  const ReadPage({super.key, required this.doc, this.title});

  final ReadDoc doc;
  final String? title;

  @override
  State<ReadPage> createState() => _ReadPageState();
}

class _ReadPageState extends State<ReadPage> {
  final TextEditingController _query = TextEditingController();
  final ScrollController _scroll = ScrollController();
  final Map<int, GlobalKey> _keys = {};
  List<int> _hits = const [];
  int _hitPos = -1;
  int _errPos = -1;

  @override
  void dispose() {
    _query.dispose();
    _scroll.dispose();
    super.dispose();
  }

  GlobalKey _keyFor(int line) => _keys.putIfAbsent(line, GlobalKey.new);

  void _search(String value) {
    final hits = findLines(widget.doc.lines, value);
    setState(() {
      _hits = hits;
      _hitPos = hits.isEmpty ? -1 : 0;
    });
    if (hits.isNotEmpty) _reveal(hits.first);
  }

  void _step(bool forward) {
    if (_hits.isEmpty) return;
    final pos = cyclePos(_hits.length, _hitPos, forward: forward);
    setState(() => _hitPos = pos);
    _reveal(_hits[pos]);
  }

  void _jumpError() {
    final errors = widget.doc.errors;
    if (errors.isEmpty) return;
    final pos = _errPos < 0
        ? errors.length - 1
        : cyclePos(errors.length, _errPos, forward: false);
    setState(() => _errPos = pos);
    _reveal(errors[pos]);
  }

  void _reveal(int line) {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final ctx = _keys[line]?.currentContext;
      if (!mounted || ctx == null) return;
      Scrollable.ensureVisible(
        ctx,
        alignment: 0.3,
        duration: motion(context, 180),
        curve: Curves.easeOut,
      );
    });
  }

  Future<void> _copyAll() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    await Clipboard.setData(ClipboardData(text: widget.doc.text));
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(l.readCopied)));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final doc = widget.doc;
    final current = _hitPos >= 0 ? _hits[_hitPos] : -1;
    final hitSet = _hits.toSet();
    final errorSet = doc.errors.toSet();
    final query = _query.text.trim();
    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          key: const ValueKey('read-back'),
          tooltip: l.readBack,
          onPressed: () => Navigator.of(context).maybePop(),
          icon: const Icon(Icons.arrow_back_rounded),
          style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
        ),
        title: Text(widget.title ?? l.readTitle),
        actions: [
          IconButton(
            key: const ValueKey('read-error'),
            tooltip: doc.errors.isEmpty ? l.readNoError : l.readJumpError,
            onPressed: doc.errors.isEmpty ? null : _jumpError,
            icon: const Icon(Icons.error_outline_rounded),
            style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
          ),
          IconButton(
            key: const ValueKey('read-copy'),
            tooltip: l.readCopyAll,
            onPressed: doc.isEmpty ? null : _copyAll,
            icon: const Icon(Icons.copy_rounded),
            style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
          ),
        ],
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 8, 4, 4),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    key: const ValueKey('read-search'),
                    controller: _query,
                    onChanged: _search,
                    textInputAction: TextInputAction.search,
                    decoration: InputDecoration(
                      hintText: l.readSearch,
                      isDense: true,
                      prefixIcon: const Icon(Icons.search_rounded),
                      suffixText: query.isEmpty
                          ? null
                          : _hits.isEmpty
                          ? l.readNoMatch
                          : l.readMatchCount(_hitPos + 1, _hits.length),
                    ),
                  ),
                ),
                IconButton(
                  key: const ValueKey('read-prev'),
                  tooltip: l.readPrev,
                  onPressed: _hits.isEmpty ? null : () => _step(false),
                  icon: const Icon(Icons.keyboard_arrow_up_rounded),
                  style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
                ),
                IconButton(
                  key: const ValueKey('read-next'),
                  tooltip: l.readNext,
                  onPressed: _hits.isEmpty ? null : () => _step(true),
                  icon: const Icon(Icons.keyboard_arrow_down_rounded),
                  style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
                ),
              ],
            ),
          ),
          Expanded(
            child: doc.isEmpty
                ? Center(
                    child: Text(
                      l.readEmpty,
                      key: const ValueKey('read-empty'),
                      style: TextStyle(color: c.inkMuted),
                    ),
                  )
                : SelectionArea(
                    child: SingleChildScrollView(
                      key: const ValueKey('read-scroll'),
                      controller: _scroll,
                      padding: const EdgeInsets.fromLTRB(12, 4, 12, 24),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          for (var i = 0; i < doc.lines.length; i++)
                            _line(
                              context,
                              i,
                              hit: hitSet.contains(i),
                              now: i == current,
                              error: errorSet.contains(i),
                              query: query,
                            ),
                        ],
                      ),
                    ),
                  ),
          ),
        ],
      ),
    );
  }

  Widget _line(
    BuildContext context,
    int i, {
    required bool hit,
    required bool now,
    required bool error,
    required String query,
  }) {
    final c = context.orrery;
    final text = widget.doc.lines[i];
    if (text.isEmpty) return const SizedBox(height: 10);
    final base = TextStyle(
      fontFamily: 'OrreryMono',
      fontSize: 13,
      height: 1.4,
      color: error ? c.error : c.ink,
    );
    final spans = hit ? _spans(text, query, c, now) : [TextSpan(text: text)];
    final line = Text.rich(TextSpan(style: base, children: spans));
    final keyed = hit || error;
    return Container(
      key: keyed ? _keyFor(i) : null,
      decoration: error
          ? BoxDecoration(
              border: Border(left: BorderSide(color: c.error, width: 2)),
            )
          : null,
      padding: error ? const EdgeInsets.only(left: 6) : EdgeInsets.zero,
      child: line,
    );
  }

  List<InlineSpan> _spans(String text, String query, OrreryColors c, bool now) {
    final q = query.toLowerCase();
    final lower = text.toLowerCase();
    final out = <InlineSpan>[];
    var from = 0;
    while (true) {
      final at = lower.indexOf(q, from);
      if (at < 0 || q.isEmpty) break;
      if (at > from) out.add(TextSpan(text: text.substring(from, at)));
      out.add(
        TextSpan(
          text: text.substring(at, at + q.length),
          style: TextStyle(
            backgroundColor: c.accent.withValues(alpha: now ? 0.55 : 0.25),
          ),
        ),
      );
      from = at + q.length;
    }
    if (from < text.length) out.add(TextSpan(text: text.substring(from)));
    return out;
  }
}
