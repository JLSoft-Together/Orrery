package dev.ccm.orrery.remote.feature.away.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import java.time.OffsetDateTime
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.longOrNull

const val AWAY_MIN_GAP_MILLIS = 30L * 60_000L

enum class AwayGroup { Done, Waiting, Failed, AgentsDone, AgentsFailed, Compact }

fun timeOf(value: JsonElement?): Long? {
    val p = value as? JsonPrimitive ?: return null
    if (p.isString) {
        val text = p.content
        return runCatching { Instant.parse(text).toEpochMilli() }.getOrNull()
            ?: runCatching { OffsetDateTime.parse(text).toInstant().toEpochMilli() }.getOrNull()
    }
    return p.longOrNull?.takeIf { it > 0 }
}

private fun str(value: JsonElement?): String? = value.asString()?.takeIf { it.isNotEmpty() }

data class AwayMark(val leftAt: Long, val ref: Long? = null, val statuses: Map<String, String> = emptyMap()) {
    val cutoff: Long get() = ref ?: leftAt

    fun isAfterCutoff(at: Long): Boolean = if (ref == null) at >= leftAt else at > ref
}

fun markFromSnapshot(snapshot: JsonObject?, leftAt: Long): AwayMark {
    var ref: Long? = null
    fun bump(at: Long?) {
        if (at != null && (ref == null || at > ref!!)) ref = at
    }
    val statuses = LinkedHashMap<String, String>()
    for (term in snapshot?.get("terminals").asArray().orEmpty()) {
        val t = term.asObject() ?: continue
        val id = str(t["id"])
        val status = str(t["status"])
        if (id != null && status != null) statuses[id] = status
        bump(timeOf(t["lastActivityAt"]))
        bump(timeOf(t["statusSince"]))
    }
    for (e in snapshot?.get("activity").asArray().orEmpty()) bump(timeOf(e.asObject()?.get("at")))
    return AwayMark(leftAt, ref, statuses)
}

class ActivityTally {
    var started = 0
    var ended = 0
    var compactions = 0
    var failedAgents = 0
    var completedAgents = 0
    var jobsDone = 0
    val doneIds = LinkedHashSet<String>()
    val failedIds = LinkedHashSet<String>()
    val compactIds = LinkedHashSet<String>()
    val agentDoneIds = LinkedHashSet<String>()
    val agentFailedIds = LinkedHashSet<String>()
}

fun summarizeActivity(items: List<JsonElement>, mark: AwayMark): ActivityTally {
    val out = ActivityTally()
    for (item in items) {
        val e = item.asObject() ?: continue
        val at = timeOf(e["at"]) ?: continue
        if (!mark.isAfterCutoff(at)) continue
        val id = str(e["terminalId"])
        val data = e["data"].asObject()
        when (e["kind"].asString()) {
            "terminal.started" -> out.started++
            "terminal.ended" -> out.ended++
            "terminal.compacted" -> {
                out.compactions++
                id?.let { out.compactIds += it }
            }
            "agent.failed" -> {
                out.failedAgents++
                id?.let { out.agentFailedIds += it }
            }
            "agent.completed" -> {
                out.completedAgents++
                id?.let { out.agentDoneIds += it }
            }
            "job.done" -> out.jobsDone++
            "terminal.status" -> if (id != null) {
                val from = data?.get("from").asString()
                val to = data?.get("to").asString()
                if (to == "error") out.failedIds += id else if (from == "working" && to == "idle") out.doneIds += id
            }
            "turn.completed" -> id?.let { out.doneIds += it }
            "turn.failed" -> id?.let { out.failedIds += it }
        }
    }
    return out
}

data class AwaySummary(
    val since: Long,
    val until: Long,
    val done: List<String> = emptyList(),
    val waiting: List<String> = emptyList(),
    val failed: List<String> = emptyList(),
    val started: Int = 0,
    val ended: Int = 0,
    val compactions: Int = 0,
    val failedAgents: Int = 0,
    val completedAgents: Int = 0,
    val jobsDone: Int = 0,
    val compactIds: List<String> = emptyList(),
    val agentDoneIds: List<String> = emptyList(),
    val agentFailedIds: List<String> = emptyList(),
    val partial: Boolean = false,
) {
    val awayMillis: Long get() = until - since

    fun countOf(group: AwayGroup): Int = when (group) {
        AwayGroup.Done -> done.size
        AwayGroup.Waiting -> waiting.size
        AwayGroup.Failed -> failed.size
        AwayGroup.AgentsDone -> completedAgents
        AwayGroup.AgentsFailed -> failedAgents
        AwayGroup.Compact -> compactions
    }

    fun idsOf(group: AwayGroup): List<String> = when (group) {
        AwayGroup.Done -> done
        AwayGroup.Waiting -> waiting
        AwayGroup.Failed -> failed
        AwayGroup.AgentsDone -> agentDoneIds
        AwayGroup.AgentsFailed -> agentFailedIds
        AwayGroup.Compact -> compactIds
    }

    val isQuiet: Boolean get() = AwayGroup.entries.all { countOf(it) == 0 }
}

fun computeAway(snapshot: JsonObject?, mark: AwayMark, now: Long): AwaySummary? {
    if (snapshot == null) return null
    val activity = snapshot["activity"].asArray().orEmpty()
    val terminals = snapshot["terminals"].asArray().orEmpty()
    val oldest = activity.mapNotNull { timeOf(it.asObject()?.get("at")) }.minOrNull()
    val partial = oldest != null && oldest > mark.cutoff
    val tally = summarizeActivity(activity, mark)
    val live = HashSet<String>()
    val waiting = ArrayList<Pair<String, Long?>>()
    val done = LinkedHashSet(tally.doneIds)
    val failed = LinkedHashSet(tally.failedIds)
    for (term in terminals) {
        val t = term.asObject() ?: continue
        val id = str(t["id"]) ?: continue
        live += id
        val status = str(t["status"])
        val since = timeOf(t["statusSince"])
        if (status == "waiting") waiting += id to since
        val prev = mark.statuses[id] ?: continue
        if (status == "idle" && (prev == "working" || (since != null && mark.isAfterCutoff(since)))) done += id
        if (status == "error" && prev != "error") failed += id
    }
    val waitingIds = waiting.sortedWith(compareBy(nullsLast()) { it.second }).map { it.first }
    val doneIds = done.filter { it in live && it !in waitingIds && it !in failed }.sorted()
    val failedIds = failed.filter { it in live }.sorted()
    val summary = AwaySummary(
        since = mark.leftAt,
        until = now,
        done = doneIds,
        waiting = waitingIds,
        failed = failedIds,
        started = tally.started,
        ended = tally.ended,
        compactions = tally.compactions,
        failedAgents = tally.failedAgents,
        completedAgents = tally.completedAgents,
        jobsDone = tally.jobsDone,
        compactIds = tally.compactIds.sorted(),
        agentDoneIds = tally.agentDoneIds.sorted(),
        agentFailedIds = tally.agentFailedIds.sorted(),
        partial = partial,
    )
    return summary.takeUnless { it.isQuiet }
}

fun awayDue(mark: AwayMark, now: Long): Boolean {
    val gap = now - mark.leftAt
    return gap >= 0 && gap >= AWAY_MIN_GAP_MILLIS
}
