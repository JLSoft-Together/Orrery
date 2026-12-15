import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../remote/role_provider.dart';
import 'commands.dart';
import 'widgets/common.dart';

bool canFullOn(WidgetRef ref, String machineId) =>
    ref.read(machineRoleProvider(machineId)).canFull;

bool requireFull(BuildContext context, WidgetRef ref, String machineId) {
  if (canFullOn(ref, machineId)) return true;
  toast(context, context.l10n.roleNeedFull);
  return false;
}
