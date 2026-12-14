import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import 'sleep_providers.dart';

class SleepTile extends ConsumerWidget {
  const SleepTile({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final config = ref.watch(sleepProvider);
    final notifier = ref.read(sleepProvider.notifier);
    return OrreryCard(
      padding: EdgeInsets.zero,
      child: Column(
        children: [
          SwitchListTile(
            key: const ValueKey('sleep-switch'),
            secondary: const Icon(Icons.bedtime_outlined),
            title: Text(l.sleepTitle),
            subtitle: Text(l.sleepHint),
            value: config.enabled,
            onChanged: (on) => notifier.update(config.copyWith(enabled: on)),
          ),
          QuietSize(
            child: config.enabled
                ? Column(
                    children: [
                      Divider(height: 1, color: context.orrery.line),
                      _TimeRow(
                        key: const ValueKey('sleep-start'),
                        icon: Icons.nights_stay_outlined,
                        label: l.sleepStart,
                        minute: config.startMin,
                        onPick: (m) =>
                            notifier.update(config.copyWith(startMin: m)),
                      ),
                      Divider(height: 1, color: context.orrery.line),
                      _TimeRow(
                        key: const ValueKey('sleep-end'),
                        icon: Icons.wb_sunny_outlined,
                        label: l.sleepEnd,
                        minute: config.endMin,
                        onPick: (m) =>
                            notifier.update(config.copyWith(endMin: m)),
                      ),
                      Divider(height: 1, color: context.orrery.line),
                      SwitchListTile(
                        key: const ValueKey('sleep-keep-waiting'),
                        secondary: const Icon(
                          Icons.notifications_active_outlined,
                        ),
                        title: Text(l.sleepKeepWaiting),
                        value: config.keepWaiting,
                        onChanged: (on) =>
                            notifier.update(config.copyWith(keepWaiting: on)),
                      ),
                      Divider(height: 1, color: context.orrery.line),
                      SwitchListTile(
                        key: const ValueKey('sleep-keep-error'),
                        secondary: const Icon(Icons.error_outline_rounded),
                        title: Text(l.sleepKeepError),
                        value: config.keepError,
                        onChanged: (on) =>
                            notifier.update(config.copyWith(keepError: on)),
                      ),
                    ],
                  )
                : const SizedBox(width: double.infinity),
          ),
        ],
      ),
    );
  }
}

class _TimeRow extends StatelessWidget {
  const _TimeRow({
    super.key,
    required this.icon,
    required this.label,
    required this.minute,
    required this.onPick,
  });

  final IconData icon;
  final String label;
  final int minute;
  final ValueChanged<int> onPick;

  @override
  Widget build(BuildContext context) {
    final time = TimeOfDay(hour: minute ~/ 60, minute: minute % 60);
    final text = MaterialLocalizations.of(context).formatTimeOfDay(
      time,
      alwaysUse24HourFormat: MediaQuery.alwaysUse24HourFormatOf(context),
    );
    return ListTile(
      minTileHeight: 56,
      leading: Icon(icon),
      title: Text(label),
      trailing: Text(text, style: Theme.of(context).textTheme.titleSmall),
      onTap: () async {
        final picked = await showTimePicker(
          context: context,
          initialTime: time,
        );
        if (picked != null) onPick(picked.hour * 60 + picked.minute);
      },
    );
  }
}
