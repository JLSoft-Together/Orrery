package dev.ccm.orrery.remote.feature.pipeline.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.cleanCount
import dev.ccm.orrery.remote.remote.store.cleanText
import dev.ccm.orrery.remote.remote.store.isTrue
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

const val PIPELINE_MAX_PROJECTS = 6
const val PIPELINE_MAX_PIPELINES = 6
const val PIPELINE_MAX_PHASES = 60
const val PIPELINE_MAX_WPS = 40
const val PIPELINE_TEXT_MAX = 200
private const val COUNT_MAX = 1_000_000L

private val PANE_KEY = Regex("""[A-Za-z0-9._:@-]{1,128}""")
private val WP_NUMBER = Regex("""[0-9A-Za-z]{1,40}""")
private val PIPELINE_STATUSES = setOf("running", "waiting", "done", "stopped")
private val WP_REPORTS = setOf("DONE", "PARTIAL", "BLOCKED")

enum class PhaseState { Todo, Running, Done, Failed }

data class PipelinePhase(val id: String, val state: PhaseState, val note: String? = null)

data class PipelineInfo(
    val id: String,
    val kind: String,
    val status: String,
    val phases: List<PipelinePhase>,
    val gate: String? = null,
    val gateNote: String? = null,
) {
    val done: Int
        get() = phases.count { it.state == PhaseState.Done }
}

data class WpDiff(val files: Int, val added: Int, val removed: Int, val ahead: Int, val merged: Boolean) {
    val mergeable: Boolean
        get() = !merged && (ahead > 0 || files > 0)
}

data class WpInfo(
    val n: String,
    val report: String? = null,
    val pane: String? = null,
    val waiting: Boolean = false,
    val diff: WpDiff? = null,
)

data class PipelineProject(
    val name: String,
    val pane: String?,
    val pipelines: List<PipelineInfo>,
    val wps: List<WpInfo>,
)

data class PipelineData(val projects: List<PipelineProject>) {
    val cards: List<PipelineCard>
        get() = buildCards(projects)

    val done: Int
        get() = projects.sumOf { p -> p.pipelines.sumOf { it.done } }

    val total: Int
        get() = projects.sumOf { p -> p.pipelines.sumOf { it.phases.size } }
}

private fun paneOf(raw: JsonElement?): String? = raw.asString()?.takeIf { PANE_KEY.matches(it) }

private fun countOf(raw: JsonElement?): Int = (raw.cleanCount(COUNT_MAX) ?: 0L).toInt()

fun parsePhase(raw: JsonElement?): PipelinePhase? {
    val obj = raw.asObject() ?: return null
    val id = obj["id"].cleanText(40)
    if (id.isEmpty()) return null
    val state = when (obj["status"].asString()) {
        "running" -> PhaseState.Running
        "done" -> PhaseState.Done
        "failed" -> PhaseState.Failed
        else -> PhaseState.Todo
    }
    return PipelinePhase(id, state, obj["note"].cleanText(PIPELINE_TEXT_MAX).ifEmpty { null })
}

fun parsePipeline(raw: JsonElement?): PipelineInfo? {
    val obj = raw.asObject() ?: return null
    val phases = ArrayList<PipelinePhase>()
    for (item in obj["phases"].asArray().orEmpty()) {
        val phase = parsePhase(item) ?: continue
        phases += phase
        if (phases.size == PIPELINE_MAX_PHASES) break
    }
    if (phases.isEmpty()) return null
    val status = obj["status"].asString()
    val waiting = obj["waiting"].asObject()
    return PipelineInfo(
        id = obj["id"].cleanText(40),
        kind = obj["kind"].cleanText(60),
        status = if (status != null && status in PIPELINE_STATUSES) status else "running",
        phases = phases,
        gate = waiting?.get("gate").cleanText(60).takeIf { waiting != null },
        gateNote = waiting?.get("note").cleanText(PIPELINE_TEXT_MAX).takeIf { waiting != null },
    )
}

fun parseWpDiff(raw: JsonElement?): WpDiff? {
    val obj = raw.asObject() ?: return null
    return WpDiff(countOf(obj["files"]), countOf(obj["added"]), countOf(obj["removed"]), countOf(obj["ahead"]), obj["merged"].isTrue())
}

fun parseWp(raw: JsonElement?): WpInfo? {
    val obj = raw.asObject() ?: return null
    val n = obj["n"].asString() ?: return null
    if (!WP_NUMBER.matches(n)) return null
    val report = obj["report"].asString()
    return WpInfo(
        n = n,
        report = report?.takeIf { it in WP_REPORTS },
        pane = paneOf(obj["pane"]),
        waiting = obj["waiting"].isTrue(),
        diff = parseWpDiff(obj["diff"]),
    )
}

fun parsePipelineProject(raw: JsonElement?): PipelineProject? {
    val obj = raw.asObject() ?: return null
    val name = obj["name"].cleanText(80)
    if (name.isEmpty()) return null
    val pipelines = ArrayList<PipelineInfo>()
    for (item in obj["pipelines"].asArray().orEmpty()) {
        val pipeline = parsePipeline(item) ?: continue
        pipelines += pipeline
        if (pipelines.size == PIPELINE_MAX_PIPELINES) break
    }
    val wps = ArrayList<WpInfo>()
    for (item in obj["wps"].asArray().orEmpty()) {
        val wp = parseWp(item) ?: continue
        if (wps.any { it.n == wp.n }) continue
        wps += wp
        if (wps.size == PIPELINE_MAX_WPS) break
    }
    if (pipelines.isEmpty() && wps.isEmpty()) return null
    return PipelineProject(name, paneOf(obj["pane"]), pipelines, wps)
}

fun parsePipelineData(raw: JsonElement?): PipelineData? {
    val obj = raw.asObject() ?: return null
    val projects = ArrayList<PipelineProject>()
    for (item in obj["projects"].asArray().orEmpty()) {
        val project = parsePipelineProject(item) ?: continue
        projects += project
        if (projects.size == PIPELINE_MAX_PROJECTS) break
    }
    return PipelineData(projects)
}

fun pipelineFromReply(reply: JsonObject): PipelineData? = parsePipelineData(reply["data"].asObject() ?: reply)
