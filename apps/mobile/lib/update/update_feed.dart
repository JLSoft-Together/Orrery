import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'update_rules.dart';

const Duration updateFeedTimeout = Duration(seconds: 10);
const int updateFeedMaxBytes = 2 * 1024 * 1024;
const String updateUserAgent = 'orrery-remote';

sealed class FeedResult {
  const FeedResult();
}

class FeedRelease extends FeedResult {
  const FeedRelease(this.release);

  final ReleaseInfo? release;
}

class FeedFailure extends FeedResult {
  const FeedFailure({required this.offline});

  final bool offline;
}

abstract class ReleaseFeed {
  Future<FeedResult> latest();
}

class HttpReleaseFeed implements ReleaseFeed {
  HttpReleaseFeed({this.url = updateFeedUrl});

  final String url;

  @override
  Future<FeedResult> latest() async {
    final client = HttpClient()
      ..connectionTimeout = updateFeedTimeout
      ..userAgent = updateUserAgent;
    try {
      final request = await client
          .getUrl(Uri.parse(url))
          .timeout(updateFeedTimeout);
      request.headers
        ..set('accept', 'application/vnd.github+json')
        ..set('x-github-api-version', '2022-11-28');
      final response = await request.close().timeout(updateFeedTimeout);
      if (response.statusCode == 404) {
        await response.drain<void>();
        return const FeedRelease(null);
      }
      if (response.statusCode < 200 || response.statusCode >= 300) {
        await response.drain<void>();
        return const FeedFailure(offline: false);
      }
      final bytes = <int>[];
      await for (final chunk in response.timeout(updateFeedTimeout)) {
        bytes.addAll(chunk);
        if (bytes.length > updateFeedMaxBytes) {
          return const FeedFailure(offline: false);
        }
      }
      return FeedRelease(parseRelease(jsonDecode(utf8.decode(bytes))));
    } on FormatException {
      return const FeedFailure(offline: false);
    } on Object {
      return const FeedFailure(offline: true);
    } finally {
      client.close(force: true);
    }
  }
}
