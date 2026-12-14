import 'dart:typed_data';

import '../media/image_upload.dart';
import '../media/media_flow.dart';
import '../media/media_prefs.dart';
import 'share_model.dart';

Future<String> sharedImagePath({
  required PutCall call,
  required String root,
  required MediaPrefs prefs,
  required Uint8List bytes,
}) async {
  final flow = MediaFlow(
    call: call,
    root: root,
    prefs: prefs,
    pick: (_) async => bytes,
  );
  final put = await flow.sendImage(PickSource.gallery);
  if (put == null) throw const MediaFailure(MediaError.failed);
  return insertPath('', put.path).trim();
}

Future<String> buildInsertText({
  required SharedContent content,
  required bool dropSecrets,
  required Future<String> Function() uploadImage,
}) async {
  if (content.kind == ShareKind.image) return uploadImage();
  return planShare(content, dropSecrets: dropSecrets).text;
}
