package dev.ccm.orrery.remote.feature.home.ui

import dev.ccm.orrery.remote.feature.home.data.HomeSource
import dev.ccm.orrery.remote.feature.home.domain.MachineFacts
import dev.ccm.orrery.remote.remote.machines.Machine
import kotlinx.coroutines.flow.MutableStateFlow

class FakeHomeSource(initial: List<Machine> = emptyList()) : HomeSource {
    override val machines = MutableStateFlow(initial)
    override val facts = MutableStateFlow<Map<String, MachineFacts>>(emptyMap())
    val calls = mutableListOf<String>()
    var loadFails = false

    override suspend fun load() {
        calls += "load"
        if (loadFails) error("boom")
    }

    override suspend fun open(id: String) {
        calls += "open:$id"
    }

    override suspend fun reconnect(id: String) {
        calls += "reconnect:$id"
    }

    override fun retryNow(id: String) {
        calls += "retry:$id"
    }

    override suspend fun rename(id: String, name: String?) {
        calls += "rename:$id:$name"
        machines.value = machines.value.map { if (it.id == id) it.copy(alias = name?.ifEmpty { null }) else it }
    }

    override suspend fun forget(id: String) {
        calls += "forget:$id"
        machines.value = machines.value.filter { it.id != id }
    }
}
