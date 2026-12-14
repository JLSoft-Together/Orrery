import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/secure_kv.dart';
import 'diff_model.dart';
import 'review_model.dart';

final reviewKvProvider = Provider<SecureKv>((ref) => FlutterSecureKv());

typedef ReviewScope = (String machineId, String root);

class ReviewNotifier extends Notifier<ReviewDraft> {
  ReviewNotifier(this.scope);

  final ReviewScope scope;
  bool _dirty = false;

  String get _key => reviewKey(scope.$1, scope.$2);

  @override
  ReviewDraft build() {
    _load();
    return const ReviewDraft();
  }

  Future<void> _load() async {
    ReviewDraft loaded;
    try {
      loaded = ReviewDraft.decode(await ref.read(reviewKvProvider).read(_key));
    } catch (_) {
      loaded = const ReviewDraft(loaded: true);
    }
    if (!ref.mounted) return;
    if (!_dirty) {
      state = loaded;
      return;
    }
    final merged = ReviewDraft(
      comments: {...loaded.comments, ...state.comments},
      reviewed: {...loaded.reviewed, ...state.reviewed},
      loaded: true,
    );
    state = merged;
    _save(merged);
  }

  void _set(ReviewDraft next) {
    _dirty = true;
    state = next;
    _save(next);
  }

  Future<void> _save(ReviewDraft next) async {
    try {
      final kv = ref.read(reviewKvProvider);
      if (next.isEmpty) {
        await kv.delete(_key);
      } else {
        await kv.write(_key, next.encode());
      }
    } catch (_) {}
  }

  void put(ReviewComment comment) => _set(state.put(comment));

  void remove(String path, LineRef ref) => _set(state.remove(path, ref));

  void toggleReviewed(String path) => _set(state.toggleReviewed(path));

  void clearSent(Iterable<String> ids) => _set(state.withoutIds(ids));
}

final reviewProvider =
    NotifierProvider.family<ReviewNotifier, ReviewDraft, ReviewScope>(
      ReviewNotifier.new,
    );
