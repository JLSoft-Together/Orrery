package dev.ccm.orrery.remote.feature.outbox

import dev.ccm.orrery.remote.feature.outbox.data.OutboxFeed
import dev.ccm.orrery.remote.feature.outbox.data.OutboxSource
import dev.ccm.orrery.remote.feature.outbox.data.OutboxStore
import dev.ccm.orrery.remote.feature.outbox.domain.OutboxEntry
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

class MemoryOutboxStore : OutboxStore {
    val rows = MutableStateFlow<List<OutboxEntry>>(emptyList())
    private var next = 1L

    override fun observeMachine(machineId: String): Flow<List<OutboxEntry>> = rows.map { list -> list.filter { it.machineId == machineId } }

    override fun observePane(machineId: String, paneKey: String): Flow<List<OutboxEntry>> =
        rows.map { list -> list.filter { it.machineId == machineId && it.paneKey == paneKey } }

    override fun observeMachines(): Flow<List<String>> = rows.map { list -> list.map { it.machineId }.distinct() }

    override suspend fun count(machineId: String, paneKey: String): Int = rows.value.count { it.machineId == machineId && it.paneKey == paneKey }

    override suspend fun add(machineId: String, paneKey: String, marker: Long, text: String, createdAt: Long): Long {
        val id = next++
        rows.value = rows.value + OutboxEntry(id, machineId, paneKey, marker, text, createdAt)
        return id
    }

    override suspend fun find(id: Long): OutboxEntry? = rows.value.firstOrNull { it.id == id }

    override suspend fun setState(id: Long, state: StoredState) {
        rows.value = rows.value.map { if (it.id == id) it.copy(state = state) else it }
    }

    override suspend fun remove(id: Long) {
        rows.value = rows.value.filterNot { it.id == id }
    }

    override suspend fun prune(beforeMillis: Long) {
        rows.value = rows.value.filter { it.createdAt >= beforeMillis }
    }
}

class RecordingCommands : MachineCommands {
    val sent = mutableListOf<Pair<String, String>>()
    var failure: String? = null
    override var link: LinkState = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        val code = failure
        if (code != null) return CommandResult.Failed(CommandError(code, null, null))
        sent += (fields!!["paneKey"] as JsonPrimitive).content to (fields["text"] as JsonPrimitive).content
        return CommandResult.Ok(buildJsonObject { put("ok", true) })
    }
}

class FakeOutboxSource(ready: Boolean = true) : OutboxSource {
    val commands = RecordingCommands()
    val state = MutableStateFlow(OutboxFeed(ready, dev.ccm.orrery.remote.remote.role.DeviceRole.Full, workspace(mapOf("p1" to 0L))))

    override fun feed(machineId: String): Flow<OutboxFeed> = state

    override fun commands(machineId: String): MachineCommands = commands
}

fun workspace(markers: Map<String, Long>, menuMarkers: Map<String, Long> = emptyMap()): JsonObject = buildJsonObject {
    put(
        "tabs",
        buildJsonArray {
            add(
                buildJsonObject {
                    put("key", "t1")
                    put(
                        "panes",
                        JsonArray(
                            markers.map { (key, since) ->
                                buildJsonObject {
                                    put("key", key)
                                    if (since > 0) put("inbox", buildJsonObject { put("since", java.time.Instant.ofEpochMilli(since).toString()) })
                                    menuMarkers[key]?.let { put("menu", buildJsonObject { put("since", it) }) }
                                }
                            },
                        ),
                    )
                },
            )
        },
    )
}
