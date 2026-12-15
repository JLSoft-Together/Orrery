import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/link_state.dart';
import '../../remote/protocol.dart';
import '../../remote/providers.dart';
import '../ui_providers.dart';
import 'pipeline_model.dart';

Future<PipelineData> fetchPipeline(WidgetRef ref, String id) async {
  Future<PipelineData> fetch() async {
    final reply = await ref
        .read(machineApiProvider(id))
        .command('pipeline.get');
    final parsed = PipelineData.fromReply(reply);
    if (parsed == null) throw const RemoteCommandException('invalid');
    return parsed;
  }

  bool ready() => ref.read(linkProvider(id)).status == LinkStatus.ready;

  if (ready()) return fetch();
  PipelineData? got;
  Object? failure;
  var called = false;
  await ref
      .read(remoteHostProvider)
      .peek(
        id,
        onFresh: () async {
          called = true;
          try {
            got = await fetch();
          } on Object catch (e) {
            failure = e;
          }
        },
      );
  if (failure != null) throw failure!;
  if (got != null) return got!;
  if (!called && ready()) return fetch();
  throw const RemoteCommandException('offline');
}
