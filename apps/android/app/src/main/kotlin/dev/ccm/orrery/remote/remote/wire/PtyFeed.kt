package dev.ccm.orrery.remote.remote.wire

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

sealed interface PtyFeed {
    class Output(val chunk: PtyChunk) : PtyFeed

    class Event(val event: JsonObject) : PtyFeed

    companion object {
        fun eventOf(event: JsonObject): Event? {
            val type = (event["t"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            return if (type.startsWith("pty.")) Event(event) else null
        }
    }
}
