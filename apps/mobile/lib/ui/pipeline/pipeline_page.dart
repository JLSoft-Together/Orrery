import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/role_provider.dart';
import '../chat/chat_nav.dart';
import '../commands.dart';
import '../kit/kit.dart';
import '../theme/orrery_shape.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import 'pipeline_cards.dart';
import 'pipeline_fetch.dart';
import 'pipeline_model.dart';

class PipelinePage extends ConsumerStatefulWidget {
  const PipelinePage({super.key, required this.machineId});

  final String machineId;

  @override
  ConsumerState<PipelinePage> createState() => _PipelinePageState();
}

class _PipelinePageState extends ConsumerState<PipelinePage> {
  PipelineData? _data;
  Object? _error;
  bool _loading = true;
  int _gen = 0;
  final Set<String> _merging = {};

  String get _id => widget.machineId;

  @override
  void initState() {
    super.initState();
    unawaited(_load());
  }

  Future<void> _load() async {
    final gen = ++_gen;
    if (mounted) setState(() => _loading = true);
    try {
      final next = await fetchPipeline(ref, _id);
      if (!mounted || gen != _gen) return;
      setState(() {
        _data = next;
        _error = null;
        _loading = false;
      });
    } on Object catch (e) {
      if (!mounted || gen != _gen) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  void _open(PipelineCard card) {
    final key = card.pane;
    if (key == null) return;
    final model = ref.read(workspaceModelProvider(_id));
    final tab = model.tabOfPane(key);
    final pane = tab?.pane(key);
    if (tab == null || pane == null) {
      toast(context, context.l10n.pipPaneGone);
      return;
    }
    openSession(context, ref, _id, tab, pane);
  }

  Future<void> _merge(PipelineCard card) async {
    final n = card.mergeN;
    final key = card.mergePane;
    if (n == null || key == null) return;
    setState(() => _merging.add(card.id));
    try {
      await runCommand(context, ref, _id, 'ws.merge', {
        'paneKey': key,
        'n': n,
      }, context.l10n.pipMergeFilled);
    } finally {
      if (mounted) setState(() => _merging.remove(card.id));
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final data = _data;
    final full = ref.watch(machineRoleProvider(_id)).canFull;
    return Scaffold(
      appBar: AppBar(title: Text(l.pipTitle)),
      body: RefreshIndicator(
        onRefresh: _load,
        child: ListView(
          physics: const AlwaysScrollableScrollPhysics(),
          padding: const EdgeInsets.all(16),
          children: [
            if (_loading && data == null)
              const PipelineSkeleton()
            else if (_error != null && data == null)
              Row(
                key: const ValueKey('pipeline-error'),
                children: [
                  Icon(Icons.error_outline_rounded, size: 18, color: c.error),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      errorText(l, _error!),
                      style: TextStyle(color: c.error),
                    ),
                  ),
                  TextButton(
                    key: const ValueKey('pipeline-retry'),
                    onPressed: _load,
                    child: Text(l.retry),
                  ),
                ],
              )
            else if (data != null)
              ..._content(data, full),
          ],
        ),
      ),
    );
  }

  List<Widget> _content(PipelineData data, bool full) {
    final l = context.l10n;
    final cards = data.cards;
    if (cards.isEmpty) {
      return [SizedBox(height: 320, child: EmptyState(title: l.pipEmpty))];
    }
    return [
      if (data.total > 0) PipelineSummary(done: data.done, total: data.total),
      for (final col in PipelineColumn.values) ..._section(col, cards, full),
    ];
  }

  List<Widget> _section(PipelineColumn col, List<PipelineCard> all, bool full) {
    final cards = all.where((c) => c.column == col).toList();
    if (cards.isEmpty) return const [];
    return [
      SectionLabel(columnLabel(context.l10n, col), count: cards.length),
      for (final card in cards)
        Padding(
          padding: const EdgeInsets.only(bottom: 10),
          child: PipelineCardView(
            key: ValueKey('pipeline-card-${card.id}'),
            card: card,
            canMerge: full,
            merging: _merging.contains(card.id),
            onOpen: card.pane == null ? null : () => _open(card),
            onMerge: () => _merge(card),
          ),
        ),
    ];
  }
}
