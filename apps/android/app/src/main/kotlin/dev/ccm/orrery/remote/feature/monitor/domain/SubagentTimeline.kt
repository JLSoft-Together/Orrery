package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.core.kit.RailState
import kotlinx.serialization.json.JsonObject

const val TIMELINE_MAX_BARS = 60
const val TIMELINE_MIN_BAR_MS = 1000L
private const val LABEL_MAX = 40

data class SubBar(
    val id: String,
    val label: String,
    val rail: RailState,
    val startMs: Long,
    val endMs: Long,
    val running: Boolean,
    val depth: Int,
) {
    val lengthMs: Long
        get() = endMs - startMs
}

data class SubTimeline(val fromMs: Long, val toMs: Long, val bars: List<SubBar>) {
    val running: Int
        get() = bars.count { it.running }

    private val span: Long
        get() = maxOf(1L, toMs - fromMs)

    fun startFraction(bar: SubBar): Float = ((bar.startMs - fromMs).toDouble() / span).toFloat()

    fun widthFraction(bar: SubBar): Float = ((bar.endMs - bar.startMs).toDouble() / span).toFloat().coerceIn(0f, 1f)
}

private fun labelOf(agent: JsonObject): String {
    val text = (str(agent["name"]) ?: str(agent["type"]) ?: "").trim()
    val kept = text.codePoints().filter { it >= 0x20 && it != 0x7f }.limit(LABEL_MAX.toLong()).toArray()
    return String(kept, 0, kept.size)
}

fun parseSubTimeline(snapshot: JsonObject?, terminalId: String?, nowMs: Long): SubTimeline? {
    if (snapshot == null || terminalId == null) return null
    val mine = maps(snapshot["agents"]).filter { str(it["terminalId"]) == terminalId }
    val byId = HashMap<String, JsonObject>()
    for (a in mine) byId[str(a["id"]) ?: ""] = a

    fun depthOf(agent: JsonObject): Int {
        var depth = 0
        var cur = agent
        val seen = HashSet<String>()
        while (true) {
            val parent = str(cur["parentId"])
            if (parent == null || !seen.add(parent)) return depth
            val next = byId[parent] ?: return depth
            if (str(next["role"]) != "main") depth++
            cur = next
        }
    }

    val bars = ArrayList<SubBar>()
    for (a in mine) {
        if (str(a["role"]) != "subagent") continue
        val id = str(a["id"]) ?: continue
        val start = parseIsoMillis(str(a["startedAt"])) ?: continue
        val status = str(a["status"])
        val completed = parseIsoMillis(str(a["completedAt"]))
        val running = (status == "working" || status == "waiting") && completed == null
        val end = if (running) nowMs else completed ?: parseIsoMillis(str(a["updatedAt"])) ?: start
        bars.add(
            SubBar(
                id = id,
                label = labelOf(a),
                rail = railOfStatus(status),
                startMs = start,
                endMs = if (end < start + TIMELINE_MIN_BAR_MS) start + TIMELINE_MIN_BAR_MS else end,
                running = running,
                depth = depthOf(a),
            ),
        )
    }
    val sorted = bars.sortedWith(compareBy<SubBar> { it.startMs }.thenBy { it.id })
    val shown = if (sorted.size > TIMELINE_MAX_BARS) sorted.subList(sorted.size - TIMELINE_MAX_BARS, sorted.size) else sorted
    if (shown.isEmpty()) return SubTimeline(nowMs, nowMs, emptyList())
    val from = shown.minOf { it.startMs }
    val to = shown.maxOf { it.endMs }
    return SubTimeline(from, if (to < from + TIMELINE_MIN_BAR_MS) from + TIMELINE_MIN_BAR_MS else to, shown)
}
