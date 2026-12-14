import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../remote/link_state.dart';
import '../remote/providers.dart';
import '../ui/multi_machine_providers.dart';
import '../ui/ui_providers.dart';
import 'apk_io.dart';
import 'apk_offer.dart';
import 'apk_relay.dart';

const Duration apkRelayConnectWait = Duration(seconds: 25);

ApkRelay? relayFor(BuildContext context, ApkOffer offer) {
  final id = offer.machine;
  if (offer.ticket == null || id == null) return null;
  final ProviderContainer container;
  try {
    container = ProviderScope.containerOf(context, listen: false);
  } on Object {
    return null;
  }
  return relayWith(container, id);
}

ApkRelay relayWith(
  ProviderContainer container,
  String id, {
  Duration wait = apkRelayConnectWait,
}) {
  var entered = false;
  Future<bool> connect() async {
    final machine = container
        .read(machinesProvider)
        .where((m) => m.id == id && !m.revoked)
        .firstOrNull;
    if (machine == null) return false;
    if (!entered) {
      entered = true;
      container.read(openMachinesProvider.notifier).enter(id);
    }
    final until = DateTime.now().add(wait);
    while (DateTime.now().isBefore(until)) {
      final status = container.read(linkProvider(id)).status;
      if (status == LinkStatus.ready) return true;
      if (status == LinkStatus.revoked || status == LinkStatus.protoTooOld) {
        return false;
      }
      await Future<void>.delayed(const Duration(milliseconds: 250));
    }
    return false;
  }

  void release() {
    if (!entered) return;
    entered = false;
    container.read(openMachinesProvider.notifier).leave(id);
  }

  return RelayApkSource(
    connect: connect,
    call: (fields) => container
        .read(machineApiProvider(id))
        .command('apk.chunk', fields, apkChunkTimeout),
    release: release,
  );
}
