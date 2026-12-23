package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

const val ADOPT_COMMAND = "session.adopt"
const val ADOPT_WAIT_MS = 8_000
const val ADOPT_WAIT_TIMEOUT_MS = 15_000L

enum class AdoptPlan { Idle, Busy, Asking, Gone }

fun parseAdoptPlan(raw: JsonElement?): AdoptPlan? = when (str(raw)) {
    "idle" -> AdoptPlan.Idle
    "busy" -> AdoptPlan.Busy
    "asking" -> AdoptPlan.Asking
    "gone" -> AdoptPlan.Gone
    else -> null
}

enum class AdoptStage {
    Waiting,
    Asking,
    Stopping,
    Open,
    Failed,
    Canceled,
    Unknown,
    ;

    val isFinal: Boolean
        get() = this == Open || this == Failed || this == Canceled || this == Unknown
}

fun parseAdoptStage(raw: JsonElement?): AdoptStage = when (str(raw)) {
    "waiting" -> AdoptStage.Waiting
    "asking" -> AdoptStage.Asking
    "stopping" -> AdoptStage.Stopping
    "open" -> AdoptStage.Open
    "failed" -> AdoptStage.Failed
    "canceled" -> AdoptStage.Canceled
    else -> AdoptStage.Unknown
}

fun canAdopt(role: DeviceRole): Boolean = role.canChat

private fun fieldsOf(vararg pairs: Pair<String, JsonElement>): JsonObject = JsonObject(mapOf(*pairs))

fun adoptListFields(): JsonObject = fieldsOf("op" to JsonPrimitive("list"))

fun adoptStartFields(terminalId: String): JsonObject =
    fieldsOf("op" to JsonPrimitive("start"), "terminalId" to JsonPrimitive(terminalId))

fun adoptConfirmFields(terminalId: String, stamp: JsonElement?): JsonObject {
    val base = mutableMapOf<String, JsonElement>("op" to JsonPrimitive("confirm"), "terminalId" to JsonPrimitive(terminalId))
    if (stamp != null && stamp !is JsonNull) base["stamp"] = stamp
    return JsonObject(base)
}

fun adoptCancelFields(flow: String?, terminalId: String): JsonObject =
    if (flow != null) {
        fieldsOf("op" to JsonPrimitive("cancel"), "flow" to JsonPrimitive(flow))
    } else {
        fieldsOf("op" to JsonPrimitive("cancel"), "terminalId" to JsonPrimitive(terminalId))
    }

fun adoptWaitFields(flow: String, ms: Int = ADOPT_WAIT_MS): JsonObject =
    fieldsOf("op" to JsonPrimitive("wait"), "flow" to JsonPrimitive(flow), "ms" to JsonPrimitive(ms))

fun parseExternalIds(reply: JsonObject): Set<String> =
    (reply["external"] as? JsonArray)?.mapNotNull { str(it) }?.toSet().orEmpty()

data class AdoptOffer(val plan: AdoptPlan, val terminalId: String, val title: String, val stamp: JsonElement? = null, val fresh: Boolean = false) {
    companion object {
        fun parse(reply: JsonObject, fallbackId: String): AdoptOffer? {
            val plan = parseAdoptPlan(reply["plan"]) ?: return null
            return AdoptOffer(
                plan = plan,
                terminalId = str(reply["terminalId"]) ?: fallbackId,
                title = str(reply["title"]) ?: fallbackId,
                stamp = reply["stamp"]?.takeIf { it !is JsonNull },
                fresh = reply["fresh"] == JsonPrimitive(true),
            )
        }
    }
}

data class AdoptFlowInfo(val flow: String, val stage: AdoptStage, val reason: String? = null, val plan: AdoptPlan? = null) {
    companion object {
        fun parse(reply: JsonObject): AdoptFlowInfo? {
            val flow = str(reply["flow"]) ?: return null
            return AdoptFlowInfo(flow, parseAdoptStage(reply["stage"]), str(reply["reason"]), parseAdoptPlan(reply["plan"]))
        }
    }
}

fun terminalSignature(snapshot: JsonObject?): String =
    maps(snapshot?.get("terminals")).mapNotNull { t -> str(t["id"])?.let { "$it:${str(t["status"]).orEmpty()}" } }.joinToString(",")

enum class AdoptReason { InPane, Changed, NoResume, Self, Unavailable, NewTurn, Timeout, Stuck, Stopping, Denied, Offline, Internal }

fun adoptReasonOf(code: String?): AdoptReason = when (code) {
    "inPane" -> AdoptReason.InPane
    "notFound", "pid", "session" -> AdoptReason.Changed
    "provider", "noSession", "noCwd", "noPid" -> AdoptReason.NoResume
    "self" -> AdoptReason.Self
    "unavailable" -> AdoptReason.Unavailable
    "newTurn" -> AdoptReason.NewTurn
    "timeout" -> AdoptReason.Timeout
    "stuck" -> AdoptReason.Stuck
    "stopping" -> AdoptReason.Stopping
    "denied" -> AdoptReason.Denied
    "offline" -> AdoptReason.Offline
    else -> AdoptReason.Internal
}

sealed interface AdoptReply {
    data class Ok(val body: JsonObject) : AdoptReply

    data class Err(val code: String) : AdoptReply
}

fun adoptReplyOf(raw: JsonObject): AdoptReply {
    val body = raw["data"] as? JsonObject ?: raw
    val ok = (body["ok"] as? JsonPrimitive)?.content
    return if (ok == "false") AdoptReply.Err(str(body["error"]) ?: "internal") else AdoptReply.Ok(body)
}

fun interface AdoptCall {
    suspend fun call(fields: JsonObject, timeoutMillis: Long?): AdoptReply
}

val NoAdoptCall = AdoptCall { _, _ -> AdoptReply.Err("unavailable") }
