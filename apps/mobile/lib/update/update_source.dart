import 'dart:io';

import '../install/apk_io.dart';
import 'update_feed.dart';
import 'update_rules.dart';

const int updateMaxRedirects = 5;

class RedirectApkSource implements ApkSource {
  HttpClient? _client;

  @override
  Future<ApkResponse> open(Uri url) async {
    final client = _client ??= HttpClient()
      ..connectionTimeout = apkConnectTimeout
      ..autoUncompress = false
      ..userAgent = updateUserAgent;
    var target = url;
    for (var hop = 0; hop <= updateMaxRedirects; hop++) {
      if (!isAllowedDownload(target.toString())) {
        throw const HttpException('host');
      }
      final request = await client.getUrl(target).timeout(apkConnectTimeout)
        ..followRedirects = false;
      final response = await request.close().timeout(apkConnectTimeout);
      final status = response.statusCode;
      if (status >= 300 && status < 400) {
        final location = response.headers.value(HttpHeaders.locationHeader);
        await response.drain<void>();
        if (location == null) throw const HttpException('location');
        target = target.resolve(location);
        continue;
      }
      final length = response.contentLength;
      return ApkResponse(
        status: status,
        length: length < 0 ? null : length,
        body: response,
      );
    }
    throw const HttpException('redirects');
  }

  @override
  void close() {
    _client?.close(force: true);
    _client = null;
  }
}
