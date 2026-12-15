package dev.ccm.orrery.remote.feature.home.data

import dev.ccm.orrery.remote.feature.home.domain.MachineFacts
import dev.ccm.orrery.remote.remote.machines.Machine
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow

interface HomeSource {
    val machines: StateFlow<List<Machine>>
    val facts: Flow<Map<String, MachineFacts>>

    suspend fun load()

    suspend fun open(id: String)

    suspend fun reconnect(id: String)

    fun retryNow(id: String)

    suspend fun rename(id: String, name: String?)

    suspend fun forget(id: String)
}
