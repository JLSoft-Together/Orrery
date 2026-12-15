package dev.ccm.orrery.remote.feature.viewers.data

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewDraft
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewKey
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.updateAndGet
import kotlinx.coroutines.launch

class ReviewBoard(private val key: String, private val kv: SecureKv, scope: CoroutineScope) {
    private val flow = MutableStateFlow(ReviewDraft())
    private val saves = Channel<ReviewDraft>(Channel.CONFLATED)
    private var dirty = false

    val draft: StateFlow<ReviewDraft> = flow.asStateFlow()

    init {
        scope.launch {
            val loaded = runCatching { ReviewDraft.decode(kv.read(key)) }.getOrDefault(ReviewDraft(loaded = true))
            if (!dirty) {
                flow.value = loaded
            } else {
                val merged = flow.updateAndGet { ReviewDraft(loaded.comments + it.comments, loaded.reviewed + it.reviewed, loaded = true) }
                saves.trySend(merged)
            }
        }
        scope.launch {
            for (next in saves) {
                runCatching { if (next.isEmpty) kv.delete(key) else kv.write(key, next.encode()) }
            }
        }
    }

    private fun set(transform: (ReviewDraft) -> ReviewDraft) {
        dirty = true
        saves.trySend(flow.updateAndGet(transform))
    }

    fun put(comment: ReviewComment) = set { it.put(comment) }

    fun remove(path: String, ref: LineRef) = set { it.remove(path, ref) }

    fun toggleReviewed(path: String) = set { it.toggleReviewed(path) }

    fun clearSent(ids: Iterable<String>) = set { it.withoutIds(ids) }
}

class ReviewBoards(private val kv: SecureKv, private val scope: CoroutineScope) {
    private val boards = ConcurrentHashMap<String, ReviewBoard>()

    fun of(machineId: String, root: String): ReviewBoard {
        val key = reviewKey(machineId, root)
        return boards.getOrPut(key) { ReviewBoard(key, kv, scope) }
    }
}
