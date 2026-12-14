import 'dart:async';
import 'dart:convert';

import '../remote/protocol.dart';
import 'apk_io.dart';
import 'apk_offer.dart';

const int apkChunkBytes = 262144;
const Duration apkChunkTimeout = Duration(seconds: 20);

typedef ApkChunkCall = Future<JsonMap> Function(JsonMap fields);

ApkError relayErrorOf(String code) => switch (code) {
  'invalid' || 'expired' || 'used' => ApkError.expired,
  'offline' => ApkError.relay,
  _ => ApkError.interrupted,
};

class RelayApkSource implements ApkRelay {
  RelayApkSource({required this.connect, required this.call, this.release});

  final Future<bool> Function() connect;
  final ApkChunkCall call;
  final void Function()? release;

  bool _closed = false;
  bool _released = false;

  Future<List<int>> _chunk(String ticket, int offset, int size) async {
    final JsonMap reply;
    try {
      reply = await call({'ticket': ticket, 'offset': offset});
    } on RemoteCommandException catch (e) {
      throw ApkFailure(relayErrorOf(e.code));
    }
    final b64 = reply['b64'];
    final at = reply['offset'];
    final total = reply['total'];
    if (b64 is! String || at != offset) {
      throw const ApkFailure(ApkError.interrupted);
    }
    if (total is! int || total != size) throw const ApkFailure(ApkError.size);
    final List<int> bytes;
    try {
      bytes = base64.decode(b64);
    } on FormatException {
      throw const ApkFailure(ApkError.interrupted);
    }
    if (bytes.length > apkChunkBytes) {
      throw const ApkFailure(ApkError.interrupted);
    }
    if (reply['eof'] != true && bytes.length != apkChunkBytes) {
      throw const ApkFailure(ApkError.interrupted);
    }
    return bytes;
  }

  @override
  Future<ApkResponse> open(String ticket, int size) async {
    _closed = false;
    _released = false;
    if (!await connect()) throw const ApkFailure(ApkError.relay);
    final first = await _chunk(ticket, 0, size);
    return ApkResponse(
      status: 200,
      length: size,
      body: _stream(ticket, size, first),
    );
  }

  Stream<List<int>> _stream(String ticket, int size, List<int> first) async* {
    var offset = 0;
    var bytes = first;
    while (true) {
      if (_closed) return;
      yield bytes;
      offset += bytes.length;
      if (offset >= size) return;
      if (bytes.length != apkChunkBytes) return;
      final next = await _chunk(ticket, offset, size);
      bytes = next;
    }
  }

  @override
  void close() {
    _closed = true;
    if (_released) return;
    _released = true;
    release?.call();
  }
}
