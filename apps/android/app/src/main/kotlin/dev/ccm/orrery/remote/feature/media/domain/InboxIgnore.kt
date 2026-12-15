package dev.ccm.orrery.remote.feature.media.domain

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val INBOX_IGNORE_LINE = ".orrery/inbox/"

private val COVERS = setOf(
    ".orrery",
    ".orrery/",
    "/.orrery",
    "/.orrery/",
    ".orrery/inbox",
    ".orrery/inbox/",
    "/.orrery/inbox",
    "/.orrery/inbox/",
    ".orrery/*",
    ".orrery/**",
)

enum class IgnoreResult { Added, Already, Waiting }

fun ignoresInbox(text: String): Boolean = text.split(Regex("\r?\n")).any { it.trim() in COVERS }

fun withInboxIgnore(text: String, eol: String = "\n"): String {
    if (text.isEmpty()) return "$INBOX_IGNORE_LINE$eol"
    val tail = if (text.endsWith("\n")) "" else eol
    return "$text$tail$INBOX_IGNORE_LINE$eol"
}

fun joinRoot(root: String, name: String): String {
    val back = root.contains('\\') && !root.contains('/')
    val sep = if (back) "\\" else "/"
    return root.replace(Regex("[\\\\/]+$"), "") + sep + name
}

suspend fun addInboxIgnore(call: DeskCall, root: String): IgnoreResult {
    val path = joinRoot(root, ".gitignore")
    var text = ""
    var eol = "\n"
    var base: JsonPrimitive? = null
    val read = call.call("fs.read", buildJsonObject { put("path", path) }, null).map
    val kind = (read["kind"] as? JsonPrimitive)?.takeIf { it.isString }?.content
    if (kind == "text") {
        text = (read["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: ""
        val rawEol = (read["eol"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        eol = if (rawEol == "crlf" || rawEol == "\r\n") "\r\n" else "\n"
        base = (read["mtimeMs"] as? JsonPrimitive)?.takeIf { !it.isString }
    } else if (kind != "missing") {
        throw DeskFailure("failed")
    }
    if (ignoresInbox(text)) return IgnoreResult.Already
    val fields = buildJsonObject {
        put("path", path)
        put("text", withInboxIgnore(text, eol))
        if (base != null) put("base", base)
    }
    return if (call.call("fs.write", fields, null).pending) IgnoreResult.Waiting else IgnoreResult.Added
}
