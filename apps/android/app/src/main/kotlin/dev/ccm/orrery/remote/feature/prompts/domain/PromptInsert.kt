package dev.ccm.orrery.remote.feature.prompts.domain

data class InsertResult(val text: String, val cursor: Int)

fun insertAtCursor(text: String, selStart: Int, selEnd: Int, insert: String, limit: Int = COMPOSER_LIMIT): InsertResult? {
    if (insert.isEmpty()) return InsertResult(text, selStart.coerceIn(0, text.length))
    val start = selStart.coerceIn(0, text.length)
    val end = selEnd.coerceIn(start, text.length)
    val before = text.substring(0, start)
    val glue = if (before.isNotEmpty() && !before.last().isWhitespace()) " " else ""
    val added = glue + insert
    val next = before + added + text.substring(end)
    if (next.length > limit) return null
    return InsertResult(next, before.length + added.length)
}
