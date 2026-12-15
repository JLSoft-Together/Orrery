package dev.ccm.orrery.remote.feature.checklist.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull

const val MAX_CHECKLIST_ITEMS = 50
const val CHECKLIST_POLL_MS = 3_000L
const val CHECKLIST_SLOW_POLL_MS = 30_000L
const val CHECKLIST_POLL_MAX = 200
const val CONFIRM_RELOAD_MS = 800L

enum class CheckView { None, Idle, Running, Pass, Fail, Stale }

data class ChecklistItem(val id: String, val text: String, val done: Boolean, val byAgent: Boolean)

data class ChecklistData(
    val items: List<ChecklistItem>,
    val script: String,
    val state: String,
    val checkHead: String,
    val head: String,
) {
    val open: Int
        get() = items.count { !it.done }

    val view: CheckView
        get() {
            if (script.isEmpty()) return CheckView.None
            return when (state) {
                "running" -> CheckView.Running
                "pass", "fail" -> when {
                    head.isNotEmpty() && checkHead.isNotEmpty() && head != checkHead -> CheckView.Stale
                    state == "pass" -> CheckView.Pass
                    else -> CheckView.Fail
                }
                else -> CheckView.Idle
            }
        }

    val ready: Boolean
        get() = open == 0 && view == CheckView.Pass

    val canRun: Boolean
        get() = script.isNotEmpty()

    companion object {
        fun parse(map: JsonObject): ChecklistData {
            val raw = map["items"] as? JsonArray
            val check = map["check"] as? JsonObject
            return ChecklistData(
                items = raw?.take(MAX_CHECKLIST_ITEMS)?.mapNotNull(::item).orEmpty(),
                script = text(check?.get("script")),
                state = text(check?.get("state")),
                checkHead = text(check?.get("head")),
                head = text(map["head"]),
            )
        }

        private fun item(element: JsonElement): ChecklistItem? {
            val map = element as? JsonObject ?: return null
            val id = (map["id"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            val text = (map["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            val done = (map["done"] as? JsonPrimitive)?.booleanOrNull == true
            val agent = (map["by"] as? JsonPrimitive)?.takeIf { it.isString }?.content == "agent"
            return ChecklistItem(id, text, done, agent)
        }

        private fun text(value: JsonElement?): String = (value as? JsonPrimitive)?.takeIf { it.isString }?.content.orEmpty()
    }
}

fun checklistBaseName(path: String): String {
    val trimmed = path.trimEnd('/', '\\')
    val cut = maxOf(trimmed.lastIndexOf('/'), trimmed.lastIndexOf('\\'))
    return if (cut < 0) trimmed else trimmed.substring(cut + 1)
}

fun pollDelay(ticks: Int): Long = if (ticks >= CHECKLIST_POLL_MAX) CHECKLIST_SLOW_POLL_MS else CHECKLIST_POLL_MS
