import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'device_role.dart';
import 'providers.dart';

final machineRoleProvider = Provider.family<DeviceRole, String>(
  (ref, machineId) => roleOfHelloMap(
    ref.watch(machineViewProvider(machineId).select((v) => v.hello)),
  ),
);
