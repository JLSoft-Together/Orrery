package dev.ccm.orrery.remote.feature.viewers.domain.run

import dev.ccm.orrery.remote.feature.viewers.domain.num
import dev.ccm.orrery.remote.feature.viewers.domain.objects
import dev.ccm.orrery.remote.feature.viewers.domain.flag
import dev.ccm.orrery.remote.feature.viewers.domain.str
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

const val RUN_LOG_MAX = 2000
const val CRASH_LINES_MAX = 80
const val CRASH_CHARS_MAX = 6000

private val crashStart = Regex("FATAL EXCEPTION|Unhandled Exception|E/flutter")
private val crashTail = Regex("""^\s*(at\s|#\d+\s|Caused by|\.\.\. \d+ more|<asynchronous suspension>)""")

fun isCrashStart(text: String): Boolean = crashStart.containsMatchIn(text)

data class RunLogLine(
    val n: Int,
    val stream: String,
    val text: String,
    val level: String? = null,
    val tag: String? = null,
    val crash: Boolean = false,
) {
    companion object {
        fun parse(raw: JsonObject): RunLogLine? {
            val n = raw["n"].num()?.toInt() ?: return null
            val text = (raw["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            return RunLogLine(n, raw["stream"].str() ?: "app", text, raw["level"].str(), raw["tag"].str())
        }
    }
}

data class RunLogChunk(
    val known: Boolean,
    val lines: List<RunLogLine>,
    val last: Int,
    val gap: Boolean,
    val more: Boolean,
) {
    companion object {
        fun parse(raw: JsonElement?): RunLogChunk {
            val m = raw as? JsonObject ?: return RunLogChunk(known = false, lines = emptyList(), last = 0, gap = false, more = false)
            return RunLogChunk(
                known = m["known"].flag(),
                lines = m["lines"].objects().mapNotNull { RunLogLine.parse(it) },
                last = m["last"].num()?.toInt() ?: 0,
                gap = m["gap"].flag(),
                more = m["more"].flag(),
            )
        }
    }
}

fun markCrash(lines: List<RunLogLine>): List<RunLogLine> {
    var inside = false
    return lines.map { line ->
        if (isCrashStart(line.text)) {
            inside = true
        } else if (inside && !crashTail.containsMatchIn(line.text)) {
            inside = false
        }
        if (line.crash == inside) line else line.copy(crash = inside)
    }
}

fun crashExcerpt(lines: List<RunLogLine>): String? {
    var from = lines.indexOfLast { it.crash }
    if (from < 0) return null
    while (from > 0 && lines[from - 1].crash) from--
    val block = ArrayList<String>()
    var i = from
    while (i < lines.size && lines[i].crash) {
        block += lines[i].text
        if (block.size >= CRASH_LINES_MAX) break
        i++
    }
    return block.joinToString("\n").take(CRASH_CHARS_MAX)
}

class RunLogBuffer {
    var lines: List<RunLogLine> = emptyList()
        private set
    var last: Int = 0
        private set
    var gap: Boolean = false
        private set
    var known: Boolean = false
        private set

    val hasCrash: Boolean
        get() = lines.any { it.crash }

    fun add(chunk: RunLogChunk, first: Boolean) {
        val restarted = !first && chunk.last > 0 && chunk.last < last
        val replace = first || restarted
        known = known || chunk.known
        if (chunk.gap) gap = true
        if (restarted) last = chunk.last
        if (chunk.last > last) last = chunk.last
        if (chunk.lines.isEmpty()) {
            if (restarted) lines = emptyList()
            return
        }
        val seen = lines.lastOrNull()?.n ?: 0
        val fresh = chunk.lines.filter { replace || it.n > seen }
        val merged = (if (replace) fresh else lines + fresh).takeLast(RUN_LOG_MAX)
        lines = markCrash(merged)
    }

    fun reset() {
        lines = emptyList()
        last = 0
        gap = false
        known = false
    }
}
