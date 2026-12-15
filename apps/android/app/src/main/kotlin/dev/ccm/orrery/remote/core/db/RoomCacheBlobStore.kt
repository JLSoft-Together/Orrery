package dev.ccm.orrery.remote.core.db

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.cache.CacheBlobStore

class RoomCacheBlobStore(private val dao: () -> MachineCacheDao, private val clock: AppClock) : CacheBlobStore {
    override suspend fun read(machineId: String): String? = dao().json(machineId)

    override suspend fun write(machineId: String, json: String) {
        dao().upsert(MachineCacheEntity(machineId, json, clock.nowMillis()))
    }

    override suspend fun delete(machineId: String) {
        dao().delete(machineId)
    }
}
