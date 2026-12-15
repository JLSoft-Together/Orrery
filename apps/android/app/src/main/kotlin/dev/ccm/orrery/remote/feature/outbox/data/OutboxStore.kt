package dev.ccm.orrery.remote.feature.outbox.data

import dev.ccm.orrery.remote.core.db.OutboxDao
import dev.ccm.orrery.remote.core.db.OutboxEntity
import dev.ccm.orrery.remote.feature.outbox.domain.OutboxEntry
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

interface OutboxStore {
    fun observeMachine(machineId: String): Flow<List<OutboxEntry>>

    fun observePane(machineId: String, paneKey: String): Flow<List<OutboxEntry>>

    fun observeMachines(): Flow<List<String>>

    suspend fun count(machineId: String, paneKey: String): Int

    suspend fun add(machineId: String, paneKey: String, marker: Long, text: String, createdAt: Long): Long

    suspend fun find(id: Long): OutboxEntry?

    suspend fun setState(id: Long, state: StoredState)

    suspend fun remove(id: Long)

    suspend fun prune(beforeMillis: Long)
}

class RoomOutboxStore(private val dao: () -> OutboxDao) : OutboxStore {
    override fun observeMachine(machineId: String): Flow<List<OutboxEntry>> = dao().observeMachine(machineId).map { rows -> rows.map(::toEntry) }

    override fun observePane(machineId: String, paneKey: String): Flow<List<OutboxEntry>> =
        dao().observePane(machineId, paneKey).map { rows -> rows.map(::toEntry) }

    override fun observeMachines(): Flow<List<String>> = dao().observeMachines()

    override suspend fun count(machineId: String, paneKey: String): Int = dao().count(machineId, paneKey)

    override suspend fun add(machineId: String, paneKey: String, marker: Long, text: String, createdAt: Long): Long =
        dao().insert(OutboxEntity(machineId = machineId, paneKey = paneKey, marker = marker, text = text, createdAt = createdAt, state = StoredState.Queued.code))

    override suspend fun find(id: Long): OutboxEntry? = dao().find(id)?.let(::toEntry)

    override suspend fun setState(id: Long, state: StoredState) = dao().setState(id, state.code)

    override suspend fun remove(id: Long) = dao().delete(id)

    override suspend fun prune(beforeMillis: Long) = dao().deleteOlderThan(beforeMillis)

    private fun toEntry(row: OutboxEntity) = OutboxEntry(row.id, row.machineId, row.paneKey, row.marker, row.text, row.createdAt, StoredState.of(row.state))
}
