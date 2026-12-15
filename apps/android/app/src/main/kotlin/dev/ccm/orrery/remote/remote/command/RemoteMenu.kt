package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.asWholeLong
import dev.ccm.orrery.remote.remote.store.isTrue
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive

const val MENU_ITEMS_MAX = 12

enum class RemoteMenuKind { Ask, AskMulti, Permission, Plan, Picker, CodexApproval, Unknown }

fun remoteMenuKindOf(value: String?): RemoteMenuKind = when (value) {
    "ask" -> RemoteMenuKind.Ask
    "ask-multi" -> RemoteMenuKind.AskMulti
    "permission" -> RemoteMenuKind.Permission
    "plan" -> RemoteMenuKind.Plan
    "picker" -> RemoteMenuKind.Picker
    "codex-approval" -> RemoteMenuKind.CodexApproval
    else -> RemoteMenuKind.Unknown
}

data class RemoteMenuItem(
    val index: Int,
    val label: String,
    val selected: Boolean = false,
    val checked: Boolean? = null,
    val other: Boolean = false,
    val submit: Boolean = false,
) {
    val plainChoice: Boolean get() = !other && !submit && checked == null

    companion object {
        fun parse(raw: JsonElement?): RemoteMenuItem? {
            val obj = raw.asObject() ?: return null
            val index = wholeInt(obj["index"]) ?: return null
            val label = obj["label"].asString() ?: return null
            if (index < 1 || index > MENU_ITEMS_MAX) return null
            return RemoteMenuItem(
                index = index,
                label = label,
                selected = obj["selected"].isTrue(),
                checked = checkedOf(obj["checked"]),
                other = obj["other"].isTrue(),
                submit = obj["submit"].isTrue(),
            )
        }
    }
}

data class RemoteMenu(
    val sig: String,
    val kind: RemoteMenuKind,
    val question: String,
    val items: List<RemoteMenuItem>,
    val numbered: Boolean = false,
    val confident: Boolean = false,
    val sinceMillis: Long? = null,
) {
    val answerable: List<RemoteMenuItem> get() = items.filter { !it.other }

    companion object {
        fun parse(raw: JsonElement?): RemoteMenu? {
            val obj = raw.asObject() ?: return null
            val sig = obj["sig"].asString()?.takeIf { it.isNotEmpty() } ?: return null
            val items = obj["items"].asArray().orEmpty().asSequence().mapNotNull { RemoteMenuItem.parse(it) }.take(MENU_ITEMS_MAX).toList()
            if (items.isEmpty()) return null
            return RemoteMenu(
                sig = sig,
                kind = remoteMenuKindOf(obj["kind"].asString()),
                question = obj["question"].asString().orEmpty(),
                items = items,
                numbered = obj["numbered"].isTrue(),
                confident = obj["confident"].isTrue(),
                sinceMillis = obj["since"].asWholeLong()?.takeIf { it > 0 },
            )
        }
    }
}

fun menuItemFor(menu: RemoteMenu?, sig: String, index: Int): RemoteMenuItem? {
    if (menu == null || menu.sig != sig) return null
    return menu.items.firstOrNull { it.index == index && it.plainChoice }
}

fun isStaleMenuError(code: String): Boolean = code == "stale" || code == "busy"

private fun checkedOf(raw: JsonElement?): Boolean? {
    val p = raw as? JsonPrimitive ?: return null
    if (p.isString || p is JsonNull) return null
    return when (p.content) {
        "true" -> true
        "false" -> false
        else -> null
    }
}

private fun wholeInt(raw: JsonElement?): Int? = raw.asWholeLong()?.takeIf { it in Int.MIN_VALUE..Int.MAX_VALUE }?.toInt()
