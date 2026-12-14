import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/install/apk_flow.dart';
import 'package:orrery_remote/install/apk_io.dart';
import 'package:orrery_remote/install/apk_offer.dart';
import 'package:orrery_remote/install/apk_relay.dart';
import 'package:orrery_remote/remote/protocol.dart';

import 'apk_install_test.dart' show FakeInstaller, FakeSource, offerJson, shaOf;

const String ticket = 'abcdefghijklmnop_QRST-12';

List<int> sample(int n) => List.generate(n, (i) => (i * 7 + 3) % 251);

Map<String, Object?> relayJson(List<int> data, {Object? tk = ticket}) => {
  ...offerJson(data: data, urls: const []),
  'url': null,
  'ticket': tk,
  'version': '1.4.2 (37)',
  'notes': 'Fix login',
};

class FakeDesktop {
  FakeDesktop(this.data, {this.fail});

  final List<int> data;
  final Map<int, String>? fail;
  final List<int> offsets = [];

  Future<JsonMap> call(JsonMap fields) async {
    final offset = fields['offset'] as int;
    offsets.add(offset);
    final code = fail?[offset];
    if (code != null) throw RemoteCommandException(code);
    final end = (offset + apkChunkBytes).clamp(0, data.length);
    return {
      'ok': true,
      'b64': base64.encode(data.sublist(offset, end)),
      'offset': offset,
      'total': data.length,
      'eof': end >= data.length,
    };
  }
}

void main() {
  late Directory dir;

  setUp(() => dir = Directory.systemTemp.createTempSync('apk_relay'));
  tearDown(() => dir.deleteSync(recursive: true));

  group('offer', () {
    test('a ticket without urls is valid and round-trips', () {
      final data = sample(3000);
      final offer = ApkOffer.parse(relayJson(data), machine: 'm1')!;
      expect(offer.urls, isEmpty);
      expect(offer.ticket, ticket);
      expect(offer.version, '1.4.2 (37)');
      expect(offer.notes, 'Fix login');
      final again = ApkOffer.parse(offer.encode())!;
      expect(again.ticket, ticket);
      expect(again.version, offer.version);
      expect(again.notes, offer.notes);
      expect(offer.withMachine('m2').ticket, ticket);
    });

    test('a bad ticket is dropped and no url means rejected', () {
      final data = sample(100);
      expect(ApkOffer.parse(relayJson(data, tk: 'short')), isNull);
      expect(ApkOffer.parse(relayJson(data, tk: 'a b' * 8)), isNull);
      final lan = ApkOffer.parse({...offerJson(data: data), 'ticket': '!!'})!;
      expect(lan.ticket, isNull);
      expect(lan.urls, isNotEmpty);
    });

    test('version and notes are cut', () {
      final offer = ApkOffer.parse({
        ...relayJson(sample(100)),
        'version': 'v' * 100,
        'notes': 'n\n' * 400,
      })!;
      expect(offer.version.length, 40);
      expect(offer.notes.length, lessThanOrEqualTo(240));
      expect(offer.notes.contains('\n'), isFalse);
    });
  });

  group('relay flow', () {
    ApkInstallFlow flowOf(
      ApkOffer offer,
      FakeSource source,
      FakeInstaller installer,
      FakeDesktop desktop, {
      bool connected = true,
    }) => ApkInstallFlow(
      offer: offer,
      source: source,
      installer: installer,
      dir: dir,
      idle: const Duration(seconds: 2),
      relay: RelayApkSource(connect: () async => connected, call: desktop.call),
    );

    test('no lan url goes straight to relay and reassembles bytes', () async {
      final data = sample(apkChunkBytes * 2 + 1234);
      final desktop = FakeDesktop(data);
      final source = FakeSource((_) async => throw StateError('no lan'));
      final installer = FakeInstaller();
      final flow = flowOf(
        ApkOffer.parse(relayJson(data), machine: 'm1')!,
        source,
        installer,
        desktop,
      );
      await flow.start();
      expect(flow.state.phase, ApkPhase.started);
      expect(flow.route, ApkRoute.relay);
      expect(source.opened, isEmpty);
      expect(desktop.offsets, [0, apkChunkBytes, apkChunkBytes * 2]);
      expect(await File(installer.installed.single).readAsBytes(), data);
    });

    test('lan network error falls back to relay', () async {
      final data = sample(5000);
      final desktop = FakeDesktop(data);
      final source = FakeSource(
        (_) async => throw const SocketException('no route'),
      );
      final installer = FakeInstaller();
      final offer = ApkOffer.parse({
        ...offerJson(data: data),
        'ticket': ticket,
      }, machine: 'm1')!;
      final flow = flowOf(offer, source, installer, desktop);
      await flow.start();
      expect(source.opened, hasLength(2));
      expect(flow.state.phase, ApkPhase.started);
      expect(flow.route, ApkRoute.relay);
      expect(await File(installer.installed.single).readAsBytes(), data);
    });

    test('a lan 4xx does not fall back to relay', () async {
      final data = sample(5000);
      final desktop = FakeDesktop(data);
      final source = FakeSource(
        (_) async => ApkResponse(status: 500, body: const Stream.empty()),
      );
      final offer = ApkOffer.parse({
        ...offerJson(data: data),
        'ticket': ticket,
      }, machine: 'm1')!;
      final flow = flowOf(offer, source, FakeInstaller(), desktop);
      await flow.start();
      expect(flow.state.error, ApkError.interrupted);
      expect(desktop.offsets, isEmpty);
    });

    test('used ticket maps to expired', () async {
      final data = sample(5000);
      final flow = flowOf(
        ApkOffer.parse(relayJson(data), machine: 'm1')!,
        FakeSource((_) async => throw StateError('x')),
        FakeInstaller(),
        FakeDesktop(data, fail: {0: 'used'}),
      );
      await flow.start();
      expect(flow.state.error, ApkError.expired);
    });

    test('gone mid download is interrupted and leaves no file', () async {
      final data = sample(apkChunkBytes * 2);
      final installer = FakeInstaller();
      final flow = flowOf(
        ApkOffer.parse(relayJson(data), machine: 'm1')!,
        FakeSource((_) async => throw StateError('x')),
        installer,
        FakeDesktop(data, fail: {apkChunkBytes: 'gone'}),
      );
      await flow.start();
      expect(flow.state.error, ApkError.interrupted);
      expect(installer.installed, isEmpty);
      expect(dir.listSync(), isEmpty);
    });

    test('machine not reachable gives the relay error', () async {
      final data = sample(5000);
      final flow = flowOf(
        ApkOffer.parse(relayJson(data), machine: 'm1')!,
        FakeSource((_) async => throw StateError('x')),
        FakeInstaller(),
        FakeDesktop(data),
        connected: false,
      );
      await flow.start();
      expect(flow.state.error, ApkError.relay);
    });

    test('wrong sha after relay download is rejected', () async {
      final data = sample(5000);
      final json = {
        ...relayJson(data),
        'sha256': shaOf([9, 9]),
      };
      final installer = FakeInstaller();
      final flow = flowOf(
        ApkOffer.parse(json, machine: 'm1')!,
        FakeSource((_) async => throw StateError('x')),
        installer,
        FakeDesktop(data),
      );
      await flow.start();
      expect(flow.state.error, ApkError.sha);
      expect(installer.installed, isEmpty);
    });
  });

  test('relayErrorOf maps desktop codes', () {
    expect(relayErrorOf('expired'), ApkError.expired);
    expect(relayErrorOf('invalid'), ApkError.expired);
    expect(relayErrorOf('gone'), ApkError.interrupted);
    expect(relayErrorOf('rate'), ApkError.interrupted);
    expect(relayErrorOf('timeout'), ApkError.interrupted);
    expect(relayErrorOf('denied'), ApkError.interrupted);
  });
}
