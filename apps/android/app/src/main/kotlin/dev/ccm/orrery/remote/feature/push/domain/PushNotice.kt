package dev.ccm.orrery.remote.feature.push.domain

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val PUSH_SEAL_OK_KEY = "push.sealOk"
const val PUSH_CONTENT_KEY = "push.content"
val pushKinds = setOf("done", "question", "permission", "attention", "error", "security", "test", "running", "open", "apk", "clash", "crash")
val alertKinds = setOf("clash", "crash")
val menuKinds = setOf("question", "permission", "attention")
val pushMachinePattern = Regex("^[A-Za-z0-9_-]{1,128}$")
val pushPanePattern = Regex("^[A-Za-z0-9_.:-]{1,128}$")

data class PushArrival(val data: Map<String, String>, val shown: Boolean)

data class PushNotice(
    val machine: String?,
    val kind: String,
    val title: String,
    val body: String,
    val sealed: Boolean,
    val pane: String? = null,
    val menu: PushMenu? = null,
    val startedAt: Long? = null,
    val labels: List<String> = emptyList(),
    val apk: String? = null,
    val quiet: Boolean = false,
) {
    val ongoing: Boolean get() = kind == "running"

    val alert: Boolean get() = kind in alertKinds

    val tag: String get() = "${machine ?: "orrery"}:${if (alert) kind else (pane ?: kind)}"

    val payload: String?
        get() {
            val m = machine ?: return null
            return buildJsonObject {
                put("m", JsonPrimitive(m))
                pane?.let { put("p", JsonPrimitive(it)) }
                if (alert) put("k", JsonPrimitive(kind))
                menu?.let { put("sig", JsonPrimitive(it.sig)) }
                apk?.let {
                    put("k", JsonPrimitive("apk"))
                    put("apk", JsonPrimitive(it))
                }
            }.toString()
        }
}

interface PushTexts {
    fun fixed(kind: String): Pair<String, String>

    fun titleWithMachine(machine: String, title: String): String

    val channel: String
    val runningChannel: String
    val quietChannel: String
    val alertsChannel: String
    val actionOpen: String
    val actionStop: String
    val actionInstall: String
    val stoppedTitle: String
    val stoppedBody: String
}

fun pushKind(raw: String?): String = if (raw != null && raw in pushKinds) raw else "attention"

fun fixedPushNotice(data: Map<String, String>, texts: PushTexts): PushNotice {
    val machine = data["m"]
    val pane = data["p"]
    val kind = pushKind(data["k"])
    val (title, body) = texts.fixed(kind)
    return PushNotice(
        machine = machine?.takeIf { pushMachinePattern.matches(it) },
        kind = kind,
        title = title,
        body = body,
        sealed = false,
        pane = pane?.takeIf { pushPanePattern.matches(it) },
        startedAt = data["t0"]?.toLongOrNull()?.takeIf { it > 0 },
    )
}

fun isForcedKind(kind: String?): Boolean = kind == "open" || kind == "apk" || kind in alertKinds

fun shouldShowPush(background: Boolean, shown: Boolean, resumed: Boolean, sessionOpen: Boolean): Boolean {
    if (background) return !shown
    return !(resumed && sessionOpen)
}

fun pushTapData(payload: String?): Map<String, String>? {
    if (payload == null) return null
    val obj = try {
        Json.parseToJsonElement(payload) as? JsonObject
    } catch (error: Exception) {
        null
    } ?: return null
    return buildMap {
        for ((k, v) in obj) {
            val prim = v as? JsonPrimitive ?: continue
            if (prim.isString) put(k, prim.content)
        }
    }
}

fun remoteTapData(data: Map<String, String>): Map<String, String> = data.filterKeys { it != "apk" }
