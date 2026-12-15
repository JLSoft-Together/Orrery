package dev.ccm.orrery.remote.remote.cache

interface CacheBlobStore {
    suspend fun read(machineId: String): String?

    suspend fun write(machineId: String, json: String)

    suspend fun delete(machineId: String)
}

class MemoryCacheBlobStore : CacheBlobStore {
    val data: MutableMap<String, String> = mutableMapOf()

    override suspend fun read(machineId: String): String? = synchronized(data) { data[machineId] }

    override suspend fun write(machineId: String, json: String) {
        synchronized(data) { data[machineId] = json }
    }

    override suspend fun delete(machineId: String) {
        synchronized(data) { data.remove(machineId) }
    }
}
