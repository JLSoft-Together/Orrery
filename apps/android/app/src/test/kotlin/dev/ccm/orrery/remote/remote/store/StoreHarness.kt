package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.cache.MachineCache
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject

val FIXED_NOW: Long = java.time.LocalDateTime.of(2026, 11, 12, 9, 30)
    .atZone(java.time.ZoneOffset.UTC).toInstant().toEpochMilli()

fun j(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

class StoreHarness(
    scope: CoroutineScope,
    cache: MachineCache? = null,
    tails: (() -> Map<String, ByteArray>)? = null,
    private val failWith: Throwable? = null,
    now: Long = FIXED_NOW,
) {
    val sent = mutableListOf<JsonObject>()

    val s = MachineStore(
        machineId = "m1",
        commander = { type, fields ->
            sent.add(
                buildJsonObject {
                    put("t", JsonPrimitive(type))
                    fields?.forEach { (k, v) -> put(k, v) }
                },
            )
            failWith?.let { throw it }
            j("""{"ok":true}""")
        },
        cache = cache,
        tailsSource = tails,
        clock = AppClock { now },
        scope = scope,
        workDispatcher = UnconfinedTestDispatcher((scope as? TestScope)?.testScheduler),
    )

    val v: MachineView
        get() = s.view.value

    fun snapshot(seq: Int = 5, terminals: String? = null) {
        val list = terminals ?: """[{"id":"t1","title":"one","status":"idle"}]"""
        s.handleEvent(j("""{"t":"snapshot","seq":$seq,"data":{"terminals":$list,"agents":[],"activity":[]}}"""))
    }

    fun events(seq: Int, events: String, direct: Boolean? = null) {
        val tail = if (direct == null) "" else ""","direct":$direct"""
        s.handleEvent(j("""{"t":"events","seq":$seq,"events":$events$tail}"""))
    }

    fun terminals(): JsonArray = v.snapshot!!["terminals"] as JsonArray

    fun sentTypes(): List<String?> = sent.map { it["t"].asString() }
}

fun JsonElement?.field(name: String): JsonElement? = (this as? JsonObject)?.get(name)

fun JsonElement?.text(name: String): String? = field(name).asString()
