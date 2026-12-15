package dev.ccm.orrery.remote.feature.viewers.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull

internal fun JsonElement?.str(): String? = (this as? JsonPrimitive)?.takeIf { it.isString }?.content?.takeIf { it.isNotEmpty() }

internal fun JsonElement?.num(): Double? = (this as? JsonPrimitive)?.takeIf { !it.isString }?.doubleOrNull

internal fun JsonElement?.flag(): Boolean = (this as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull == true

internal fun JsonElement?.intOr0(): Int = num()?.toInt() ?: 0

internal fun JsonElement?.objects(): List<JsonObject> = (this as? JsonArray)?.mapNotNull { it as? JsonObject }.orEmpty()

data class DirEntry(val name: String, val path: String, val directory: Boolean, val outOfRoot: Boolean) {
    companion object {
        fun parseAll(raw: JsonElement?): List<DirEntry> {
            val rows = raw.objects().mapNotNull { m ->
                val name = m["name"].str() ?: return@mapNotNull null
                val path = m["path"].str() ?: return@mapNotNull null
                DirEntry(name, path, m["directory"].flag(), m["outOfRoot"].flag())
            }
            return rows.sortedWith(
                compareBy<DirEntry> { !it.directory }.thenBy { it.name.lowercase() },
            )
        }
    }
}

enum class FileKind(val wire: String) {
    Text("text"),
    Binary("binary"),
    Image("image"),
    TooLarge("too-large"),
    Missing("missing"),
    Other(""),
    ;

    companion object {
        fun of(wire: String?): FileKind = entries.firstOrNull { it.wire == wire && wire != "" } ?: if (wire == null) Missing else Other
    }
}

data class FileView(
    val kind: FileKind,
    val path: String,
    val size: Long,
    val mtimeMs: Double,
    val text: String? = null,
    val lang: String? = null,
    val eol: String? = null,
    val bom: Boolean = false,
    val invalidUtf8: Boolean = false,
) {
    val editable: Boolean
        get() = kind == FileKind.Text && !invalidUtf8

    companion object {
        fun parse(m: JsonObject): FileView = FileView(
            kind = FileKind.of(m["kind"].str()),
            path = m["path"].str().orEmpty(),
            size = m["size"].num()?.toLong() ?: 0L,
            mtimeMs = m["mtimeMs"].num() ?: 0.0,
            text = (m["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content,
            lang = m["lang"].str(),
            eol = m["eol"].str(),
            bom = m["bom"].flag(),
            invalidUtf8 = m["invalidUtf8"].flag(),
        )
    }
}

fun mtimeJson(value: Double): JsonPrimitive =
    if (value == Math.rint(value) && kotlin.math.abs(value) < MAX_EXACT) JsonPrimitive(value.toLong()) else JsonPrimitive(value)

private const val MAX_EXACT = 9.007199254740992E15

data class ChangeEntry(
    val path: String,
    val kind: String,
    val x: String,
    val y: String,
    val origPath: String? = null,
    val added: Int? = null,
    val removed: Int? = null,
    val binary: Boolean = false,
) {
    val staged: Boolean
        get() = x != "." && x != "?"

    val unstaged: Boolean
        get() = y != "." || x == "?"

    val mark: String
        get() = when (kind) {
            "added" -> "A"
            "deleted" -> "D"
            "renamed" -> "R"
            "untracked" -> "?"
            "conflict" -> "!"
            else -> "M"
        }

    companion object {
        fun parse(m: JsonObject): ChangeEntry? {
            val path = m["path"].str() ?: return null
            return ChangeEntry(
                path = path,
                kind = m["kind"].str() ?: "modified",
                x = m["x"].str() ?: ".",
                y = m["y"].str() ?: ".",
                origPath = m["origPath"].str(),
                added = m["added"].num()?.toInt(),
                removed = m["removed"].num()?.toInt(),
                binary = m["binary"].flag(),
            )
        }
    }
}

data class ChangesStatus(
    val root: String,
    val entries: List<ChangeEntry>,
    val branch: String? = null,
    val upstream: String? = null,
    val ahead: Int = 0,
    val behind: Int = 0,
    val truncated: Boolean = false,
) {
    val staged: List<ChangeEntry>
        get() = entries.filter { it.staged }

    val unstaged: List<ChangeEntry>
        get() = entries.filter { it.unstaged }

    companion object {
        fun parse(m: JsonObject): ChangesStatus = ChangesStatus(
            root = m["root"].str().orEmpty(),
            branch = m["branch"].str(),
            upstream = m["upstream"].str(),
            ahead = m["ahead"].intOr0(),
            behind = m["behind"].intOr0(),
            truncated = m["truncated"].flag(),
            entries = m["entries"].objects().mapNotNull { ChangeEntry.parse(it) },
        )
    }
}

fun strFields(vararg pairs: Pair<String, String>): JsonObject = JsonObject(pairs.associate { it.first to JsonPrimitive(it.second) })

data class FileList(val files: List<String>, val truncated: Boolean) {
    companion object {
        fun parse(map: JsonObject): FileList = FileList(
            files = (map["files"] as? JsonArray)?.mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content }.orEmpty(),
            truncated = map["truncated"].flag(),
        )
    }
}

fun joinPath(dir: String, name: String): String {
    val windows = dir.contains('\\') && !dir.contains('/')
    val trimmed = dir.trimEnd('\\', '/')
    val sep = if (windows) '\\' else '/'
    val tail = if (windows) name.replace('/', '\\') else name
    return "$trimmed$sep$tail"
}

fun normPath(p: String): String = p.replace('\\', '/').trimEnd('/').lowercase()

fun samePath(a: String, b: String): Boolean = normPath(a) == normPath(b)

fun baseName(path: String): String {
    val trimmed = path.trimEnd('\\', '/')
    val at = maxOf(trimmed.lastIndexOf('/'), trimmed.lastIndexOf('\\'))
    return if (at < 0) trimmed else trimmed.substring(at + 1)
}

fun sizeText(bytes: Long): String = when {
    bytes < 1024 -> "$bytes B"
    bytes < 1024 * 1024 -> String.format(java.util.Locale.US, "%.1f KB", bytes / 1024.0)
    else -> String.format(java.util.Locale.US, "%.1f MB", bytes / 1048576.0)
}

fun changedUnder(event: JsonObject, type: String, root: String): Boolean {
    if (event["t"].str() != type) return false
    val eventRoot = (event["root"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return true
    return samePath(eventRoot, root)
}
