package dev.ccm.orrery.remote.feature.viewers.domain.diff

import dev.ccm.orrery.remote.feature.viewers.domain.flag
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

sealed interface DiffDoc {
    data object Binary : DiffDoc

    data object TooLarge : DiffDoc

    data object Empty : DiffDoc

    data class Text(val lines: List<DiffLine>, val stats: DiffStats) : DiffDoc
}

fun parseDiffDoc(data: JsonObject): DiffDoc {
    if (data["binary"].flag()) return DiffDoc.Binary
    if (data["tooLarge"].flag()) return DiffDoc.TooLarge
    val text = (data["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content
    if (text == null || text.isBlank()) return DiffDoc.Empty
    val lines = parseDiff(text)
    return DiffDoc.Text(lines, diffStats(lines))
}

data class DiffRequest(val path: String, val type: String, val fields: JsonObject, val root: String?) {
    val reviewable: Boolean
        get() = root != null && type == GIT_DIFF
}

const val GIT_DIFF = "git.diff"
