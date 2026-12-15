import 'package:flutter/material.dart';

import '../ui/kit/kit.dart';
import '../ui/theme/orrery_shape.dart';
import '../ui/widgets/common.dart';
import '../ui/workspace/machines_state_page.dart';

class HomeStatesTile extends StatelessWidget {
  const HomeStatesTile({super.key});

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = context.orrery;
    return OrreryCard(
      padding: EdgeInsets.zero,
      child: ListTile(
        key: const ValueKey('home-states'),
        leading: Icon(Icons.dashboard_outlined, color: c.inkMuted),
        title: Text(l.msTitle),
        trailing: Icon(Icons.chevron_right_rounded, color: c.inkMuted),
        onTap: () => Navigator.of(context).push(
          MaterialPageRoute<void>(builder: (_) => const MachinesStatePage()),
        ),
      ),
    );
  }
}
