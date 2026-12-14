import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../widgets/common.dart';
import 'diff_page.dart';
import 'review_bar.dart';
import 'review_state.dart';
import 'viewer_models.dart';

class DiffPager extends ConsumerStatefulWidget {
  const DiffPager({
    super.key,
    required this.machineId,
    required this.root,
    required this.entries,
    required this.initial,
  });

  final String machineId;
  final String root;
  final List<ChangeEntry> entries;
  final int initial;

  @override
  ConsumerState<DiffPager> createState() => _DiffPagerState();
}

class _DiffPagerState extends ConsumerState<DiffPager> {
  late final PageController _page = PageController(initialPage: widget.initial);
  late int _index = widget.initial;

  @override
  void dispose() {
    _page.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final scope = (widget.machineId, widget.root);
    final entry = widget.entries[_index];
    final seen = ref.watch(
      reviewProvider(scope).select((d) => d.reviewed.contains(entry.path)),
    );
    final scheme = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(
        titleSpacing: 0,
        toolbarHeight: 60,
        title: DiffTitle(path: entry.path),
        actions: [
          Center(
            child: Semantics(
              liveRegion: true,
              child: Text(
                l.reviewPage(_index + 1, widget.entries.length),
                key: const ValueKey('review-page'),
                style: TextStyle(fontSize: 13, color: scheme.onSurfaceVariant),
              ),
            ),
          ),
          IconButton(
            key: const ValueKey('review-seen'),
            constraints: const BoxConstraints(minWidth: 44, minHeight: 44),
            tooltip: seen ? l.reviewUnmark : l.reviewMark,
            isSelected: seen,
            icon: const Icon(Icons.check_circle_outline_rounded),
            selectedIcon: Icon(
              Icons.check_circle_rounded,
              color: scheme.primary,
            ),
            onPressed: () => ref
                .read(reviewProvider(scope).notifier)
                .toggleReviewed(entry.path),
          ),
        ],
      ),
      body: Column(
        children: [
          Expanded(
            child: PageView.builder(
              key: const ValueKey('review-pages'),
              controller: _page,
              itemCount: widget.entries.length,
              onPageChanged: (i) => setState(() => _index = i),
              itemBuilder: (context, i) {
                final e = widget.entries[i];
                return DiffPanel(
                  key: ValueKey('review-panel-${e.path}'),
                  machineId: widget.machineId,
                  path: e.path,
                  type: 'git.diff',
                  fields: {'root': widget.root, 'path': e.path},
                  root: widget.root,
                );
              },
            ),
          ),
          ReviewBar(machineId: widget.machineId, root: widget.root),
        ],
      ),
    );
  }
}
