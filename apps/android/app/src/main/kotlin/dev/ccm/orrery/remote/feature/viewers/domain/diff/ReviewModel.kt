package dev.ccm.orrery.remote.feature.viewers.domain.diff

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.put

const val REVIEW_VERSION = 1
const val REVIEW_COMMENT_MAX = 300
const val REVIEW_CODE_MAX = 120
const val REVIEW_PROMPT_MAX = 2000

fun reviewKey(machineId: String, root: String): String = "review.draft.v$REVIEW_VERSION.$machineId|$root"

fun commentId(path: String, ref: LineRef): String = "$path|${ref.key}"

fun clipCode(code: String): String {
    val one = code.trimEnd()
    return if (one.length <= REVIEW_CODE_MAX) one else one.substring(0, REVIEW_CODE_MAX) + "..."
}

data class ReviewComment(val path: String, val old: Boolean, val no: Int, val code: String, val text: String) {
    val id: String
        get() = commentId(path, LineRef(old, no))

    val ref: String
        get() = if (old) "$path:$no (old)" else "$path:$no"

    fun toJson(): JsonObject = buildJsonObject {
        put("p", path)
        put("o", old)
        put("n", no)
        put("c", code)
        put("t", text)
    }

    companion object {
        fun fromJson(raw: JsonElement?): ReviewComment? {
            val map = raw as? JsonObject ?: return null
            val path = (map["p"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            val old = (map["o"] as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull
            val no = (map["n"] as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull
            val code = (map["c"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            val text = (map["t"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            if (path == null || old == null || no == null || code == null || text == null || text.isBlank()) return null
            return ReviewComment(path, old, no, code, text)
        }
    }
}

data class ReviewDraft(
    val comments: Map<String, ReviewComment> = emptyMap(),
    val reviewed: Set<String> = emptySet(),
    val loaded: Boolean = false,
) {
    val count: Int
        get() = comments.size

    val isEmpty: Boolean
        get() = comments.isEmpty() && reviewed.isEmpty()

    fun at(path: String, ref: LineRef): ReviewComment? = comments[commentId(path, ref)]

    fun forPath(path: String): Map<String, ReviewComment> =
        comments.values.filter { it.path == path }.associateBy { LineRef(it.old, it.no).key }

    fun put(comment: ReviewComment): ReviewDraft {
        val text = comment.text.trim()
        if (text.isEmpty()) return remove(comment.path, LineRef(comment.old, comment.no))
        val clipped = if (text.length > REVIEW_COMMENT_MAX) text.substring(0, REVIEW_COMMENT_MAX) else text
        val stored = ReviewComment(comment.path, comment.old, comment.no, clipCode(comment.code), clipped)
        return copy(comments = comments + (stored.id to stored))
    }

    fun remove(path: String, ref: LineRef): ReviewDraft {
        val id = commentId(path, ref)
        return if (id in comments) copy(comments = comments - id) else this
    }

    fun withoutIds(ids: Iterable<String>): ReviewDraft {
        val drop = ids.toSet()
        return copy(comments = comments.filterKeys { it !in drop }, reviewed = emptySet())
    }

    fun toggleReviewed(path: String): ReviewDraft = copy(reviewed = if (path in reviewed) reviewed - path else reviewed + path)

    fun markLoaded(): ReviewDraft = copy(loaded = true)

    fun encode(): String = buildJsonObject {
        put("v", REVIEW_VERSION)
        put("comments", buildJsonArray { comments.values.forEach { add(it.toJson()) } })
        put("reviewed", buildJsonArray { reviewed.forEach { add(JsonPrimitive(it)) } })
    }.toString()

    companion object {
        fun decode(raw: String?): ReviewDraft {
            if (raw == null) return ReviewDraft(loaded = true)
            val map = runCatching { Json.parseToJsonElement(raw) }.getOrNull() as? JsonObject ?: return ReviewDraft(loaded = true)
            if ((map["v"] as? JsonPrimitive)?.intOrNull != REVIEW_VERSION) return ReviewDraft(loaded = true)
            val found = (map["comments"] as? JsonArray).orEmpty().mapNotNull { ReviewComment.fromJson(it) }
            val seen = (map["reviewed"] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content }
            return ReviewDraft(found.associateBy { it.id }, seen.toSet(), loaded = true)
        }
    }
}

data class ReviewPrompt(val text: String, val included: List<String>, val left: Int)

fun buildReviewPrompt(comments: Iterable<ReviewComment>, head: String, limit: Int = REVIEW_PROMPT_MAX): ReviewPrompt {
    val sorted = comments.sortedWith(
        Comparator { a, b ->
            val byPath = a.path.compareTo(b.path)
            when {
                byPath != 0 -> byPath
                a.old != b.old -> if (a.old) 1 else -1
                else -> a.no.compareTo(b.no)
            }
        },
    )
    val buffer = StringBuilder(head)
    val included = ArrayList<String>()
    for (c in sorted) {
        val block = StringBuilder("\n\n").append(c.ref)
        if (c.code.isNotBlank()) block.append("\n> ").append(c.code)
        block.append('\n').append(c.text)
        if (buffer.length + block.length > limit && included.isNotEmpty()) break
        buffer.append(block)
        included += c.id
    }
    return ReviewPrompt(buffer.toString(), included, sorted.size - included.size)
}
