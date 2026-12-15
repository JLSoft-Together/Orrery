package dev.ccm.orrery.remote.remote.caps

import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject

const val MAX_DESKTOP_CAPS = 32

const val QUEUE_CAP = "queue"

val QUEUE_SNOOZE_MINUTES: List<Int> = listOf(15, 60)

fun desktopCaps(hello: JsonObject?): Set<String> {
    val value = hello?.get("caps") as? JsonArray ?: return emptySet()
    val out = LinkedHashSet<String>()
    for (cap in value.take(MAX_DESKTOP_CAPS)) {
        val name = cap.asString()
        if (!name.isNullOrEmpty()) out.add(name)
    }
    return out
}

fun hasDesktopCap(hello: JsonObject?, name: String): Boolean = name in desktopCaps(hello)
