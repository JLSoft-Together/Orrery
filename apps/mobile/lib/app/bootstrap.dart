import 'dart:developer' as developer;
import 'dart:io';
import 'dart:ui';

import 'package:flutter/widgets.dart';
import 'package:path_provider/path_provider.dart';

import '../push/push_background.dart';
import '../push/push_gateway.dart';
import '../push/push_service.dart';
import '../push/remote_host_push.dart';
import '../push/waiting_sink.dart';
import '../remote/connection.dart';
import '../remote/crypto_rust.dart';
import '../remote/device_name.dart';
import '../remote/discovery.dart';
import '../remote/keys.dart';
import '../remote/machines.dart';
import '../remote/network_watcher.dart';
import '../remote/remote_host.dart';
import '../remote/secure_kv.dart';
import '../remote/wire.dart';
import '../sleep/local_digest.dart';

Future<PushService?> buildPushService(RemoteHost host) async {
  try {
    final kv = FlutterSecureKv();
    final service = PushService(
      gateway: FirebasePushGateway(),
      kv: kv,
      host: RemoteHostPush(host),
      platform: 'android',
      localeCode: () => PlatformDispatcher.instance.locale.languageCode,
      resumed: () =>
          WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed,
      machineKey: pairedMachineKeys(kv),
      machineLabel: pairedMachineLabels(kv),
      waiting: ChannelWaitingSink(),
      reach: (id, then) => host.peek(id, onFresh: then),
      digest: LocalDigestScheduler(),
    );
    await service.init();
    return service;
  } on Object catch (error, stack) {
    developer.log(
      'push disabled',
      name: 'orrery.push',
      error: error,
      stackTrace: stack,
    );
    return null;
  }
}

Future<RemoteHost> buildRemoteHost() async {
  final support = await getApplicationSupportDirectory();
  final cache = await getApplicationCacheDirectory();
  final secure = FlutterSecureKv();
  const crypto = RustRemoteCrypto();
  final deps = ConnectionDeps(
    crypto: crypto,
    connector: IoWireSocket.connect,
    keys: KeyStore(secure, crypto),
    machines: MachineRepository(directory: support, secure: secure),
    discovery: const BonsoirLanDiscovery(),
    network: ConnectivityNetworkWatcher(),
    config: ConnectionConfig(platform: 'android'),
  );
  final host = RemoteHost(
    deps: deps,
    cacheDirectory: Directory(
      '${cache.path}${Platform.pathSeparator}remote_cache',
    ),
    deviceName: await loadDeviceName(),
  );
  await host.init();
  return host;
}
