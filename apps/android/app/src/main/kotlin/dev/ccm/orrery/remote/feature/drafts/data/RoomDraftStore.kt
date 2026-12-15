package dev.ccm.orrery.remote.feature.drafts.data

import dev.ccm.orrery.remote.core.db.ChatDraftDao
import dev.ccm.orrery.remote.core.db.ChatDraftEntity
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.drafts.domain.DraftStore

class RoomDraftStore(private val dao: () -> ChatDraftDao, private val clock: AppClock) : DraftStore {
    override suspend fun load(machineId: String, paneKey: String): String? = dao().text(machineId, paneKey)

    override suspend fun save(machineId: String, paneKey: String, text: String) {
        dao().upsert(ChatDraftEntity(machineId, paneKey, text, clock.nowMillis()))
    }

    override suspend fun delete(machineId: String, paneKey: String) {
        dao().delete(machineId, paneKey)
    }

    override suspend fun prune(beforeMillis: Long) {
        dao().deleteOlderThan(beforeMillis)
    }
}
