package dev.ccm.orrery.remote.core.secret

interface SecureKv {
    suspend fun read(key: String): String?

    suspend fun write(key: String, value: String)

    suspend fun delete(key: String)
}

class MemorySecureKv(initial: Map<String, String> = emptyMap()) : SecureKv {
    val data: MutableMap<String, String> = initial.toMutableMap()

    override suspend fun read(key: String): String? = synchronized(data) { data[key] }

    override suspend fun write(key: String, value: String) {
        synchronized(data) { data[key] = value }
    }

    override suspend fun delete(key: String) {
        synchronized(data) { data.remove(key) }
    }
}
