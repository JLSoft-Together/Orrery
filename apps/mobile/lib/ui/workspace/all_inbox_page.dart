import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/menu_action.dart';
import '../../remote/chat_protocol.dart';
import '../../remote/providers.dart';
import '../chat/chat_nav.dart';
import '../kit/kit.dart';
import '../model/all_inbox.dart';
import '../multi_machine_providers.dart';
import '../queue/queue_card.dart';
import '../theme/orrery_shape.dart';
import '../ui_providers.dart';
import '../widgets/common.dart';
import '../widgets/expandable_text.dart';
import 'inbox_page.dart';

const Set<String> _questionReasons = {'menu', 'question', 'permission'};

String allInboxBody(BuildContext context, AllInboxRow item) {
  final row = item.row;
  if (_questionReasons.contains(row.reason)) {
    return queueQuestionText(context, row.pane);
  }
  return inboxReasonLabel(context.l10n, row);
}

class AllInboxPage extends ConsumerStatefulWidget {
  const AllInboxPage({super.key});

  @override
  ConsumerState<AllInboxPage> createState() => _AllInboxPageState();
}

class _AllInboxPageState extends ConsumerState<AllInboxPage> {
  late final OpenMachines _open;
  late final List<String> _ids;

  @override
  void initState() {
    super.initState();
    _open = ref.read(openMachinesProvider.notifier);
    _ids = [
      for (final m in ref.read(machinesProvider))
        if (!m.revoked) m.id,
    ];
    Future.microtask(() {
      for (final id in _ids) {
        _open.enter(id);
      }
    });
  }

  @override
  void dispose() {
    final open = _open;
    final ids = _ids;
    Future.microtask(() {
      for (final id in ids) {
        open.leave(id);
      }
    });
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    final inbox = ref.watch(allInboxProvider);
    return Scaffold(
      appBar: AppBar(title: Text(l.allInboxTitle)),
      body: AnimatedSwitcher(
        duration: motion(context),
        child: inbox.isEmpty
            ? Center(
                key: const ValueKey('all-empty'),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.inbox_outlined, size: 56, color: c.accent),
                    const SizedBox(height: 12),
                    Text(
                      l.inboxEmpty,
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                    const SizedBox(height: 4),
                    Text(l.inboxEmptyHint, style: TextStyle(color: c.inkMuted)),
                  ],
                ),
              )
            : ListView.builder(
                key: const ValueKey('all-list'),
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
                itemCount: inbox.rows.length,
                itemBuilder: (context, i) {
                  final item = inbox.rows[i];
                  return Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: AllInboxTile(
                      key: ValueKey('all-${item.key}'),
                      item: item,
                    ),
                  );
                },
              ),
      ),
    );
  }
}

class AllInboxTile extends ConsumerWidget {
  const AllInboxTile({super.key, required this.item});

  final AllInboxRow item;

  Future<void> _pick(
    BuildContext context,
    WidgetRef ref,
    RemoteMenuItem choice,
  ) async {
    final menu = item.row.pane.menu;
    if (menu == null) return;
    final api = ref.read(machineApiProvider(item.machineId));
    final answered = ref.read(answeredProvider.notifier);
    await runMenuAction(
      context: context,
      pane: item.row.pane,
      sig: menu.sig,
      index: choice.index,
      send: (sig, index) async {
        await api.command('ws.menu', {
          'paneKey': item.row.pane.key,
          'sig': sig,
          'index': index,
        });
        answered.add(item.key);
      },
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final c = context.orrery;
    final row = item.row;
    final pane = row.pane;
    final choices = item.inlineChoices;
    final since = row.since;
    final age = since == null
        ? ''
        : ', ${shortElapsed(l, DateTime.now().difference(since))}';
    return OrreryCard(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              AgentGlyph(agent: pane.agent, kind: pane.kind, size: 22),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      item.machineName,
                      key: ValueKey('all-machine-${item.key}'),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.w700,
                        color: c.accentInk,
                      ),
                    ),
                    Text(
                      '${row.tab.displayName}, ${pane.title}$age',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 13, color: c.inkMuted),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              Flexible(child: StatusBadge(state: pane.rail)),
            ],
          ),
          const SizedBox(height: 8),
          ExpandableText(
            allInboxBody(context, item),
            style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w600),
          ),
          if (!item.live)
            Padding(
              padding: const EdgeInsets.only(bottom: 6),
              child: Text(
                l.allInboxStale,
                style: TextStyle(fontSize: 12, color: c.inkFaint),
              ),
            ),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            children: [
              for (final choice in choices)
                OrreryButton(
                  key: ValueKey('all-pick-${item.key}-${choice.index}'),
                  label: choice.label,
                  kind: ButtonKind.secondary,
                  expand: false,
                  onPressed: () => _pick(context, ref, choice),
                ),
              OrreryButton(
                key: ValueKey('all-open-${item.key}'),
                label: l.allInboxOpenPane,
                icon: Icons.open_in_new_rounded,
                kind: ButtonKind.text,
                expand: false,
                onPressed: () =>
                    openSession(context, ref, item.machineId, row.tab, pane),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
