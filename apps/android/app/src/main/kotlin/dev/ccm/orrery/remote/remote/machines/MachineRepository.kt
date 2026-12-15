package dev.ccm.orrery.remote.remote.machines

import dev.ccm.orrery.remote.core.secret.SecureKv
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject

class MachineRepository(private val directory: File?, private val secure: SecureKv) {
    private val machines = LinkedHashMap<String, Machine>()
    private val lock = Mutex()
    private var loaded = false
    private val state = MutableStateFlow<List<Machine>>(emptyList())

    val flow: StateFlow<List<Machine>> = state.asStateFlow()

    val all: List<Machine>
        get() = state.value

    private val file: File?
        get() = directory?.let { File(it, FILE_NAME) }

    suspend fun load(): List<Machine> = lock.withLock { loadLocked() }

    fun get(id: String): Machine? = state.value.firstOrNull { it.id == id }

    suspend fun save(machine: Machine) = lock.withLock {
        loadLocked()
        val existing = machines[machine.id]
        machines[machine.id] = if (existing == null) machine else machine.withAlias(existing.alias)
        machine.relayToken?.let { secure.write(tokenKey(machine.id), it.token) }
        persistLocked()
    }

    suspend fun rename(id: String, raw: String?) = lock.withLock {
        loadLocked()
        val machine = machines[id] ?: return@withLock
        machines[id] = machine.withAlias(cleanAlias(raw))
        persistLocked()
    }

    suspend fun remove(id: String) = lock.withLock {
        loadLocked()
        machines.remove(id)
        secure.delete(tokenKey(id))
        persistLocked()
    }

    private suspend fun loadLocked(): List<Machine> {
        if (loaded) return state.value
        machines.clear()
        val source = file
        if (source != null && source.exists()) {
            val raw = runCatching { Json.parseToJsonElement(source.readText()) }.getOrNull()
            if (raw is JsonArray) {
                for (entry in raw) {
                    if (entry !is JsonObject) continue
                    val id = Machine.idOf(entry) ?: continue
                    val token = secure.read(tokenKey(id))?.let { RelayToken.parse(it) }
                    Machine.fromPublicJson(entry, token)?.let { machines[id] = it }
                }
            }
        }
        loaded = true
        publish()
        return state.value
    }

    private fun persistLocked() {
        publish()
        val target = file ?: return
        target.parentFile?.mkdirs()
        val text = JsonArray(machines.values.map { it.toPublicJson() }).toString()
        val temp = File(target.path + ".tmp")
        temp.writeText(text)
        if (!temp.renameTo(target)) {
            target.delete()
            temp.renameTo(target)
        }
    }

    private fun publish() {
        state.value = machines.values.toList()
    }

    companion object {
        const val FILE_NAME = "machines.json"

        fun tokenKey(id: String): String = "remote.relay_token.$id"
    }
}
