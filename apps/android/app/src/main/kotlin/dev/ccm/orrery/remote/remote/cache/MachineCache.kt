package dev.ccm.orrery.remote.remote.cache

import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement

class MachineCache(
    private val blobs: CacheBlobStore,
    private val dispatcher: CoroutineDispatcher = Dispatchers.Default,
) {
    private val locks = HashMap<String, Mutex>()

    private fun lockFor(machineId: String): Mutex = synchronized(locks) { locks.getOrPut(machineId) { Mutex() } }

    suspend fun save(machineId: String, entry: CacheEntry) {
        lockFor(machineId).withLock {
            try {
                val text = withContext(dispatcher) { Json.encodeToString(JsonElement.serializer(), entry.toJson()) }
                blobs.write(machineId, text)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                return
            }
        }
    }

    suspend fun load(machineId: String): CacheEntry? {
        return try {
            val text = blobs.read(machineId) ?: return null
            withContext(dispatcher) { CacheEntry.fromJson(Json.parseToJsonElement(text)) }
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            null
        }
    }

    suspend fun delete(machineId: String) {
        lockFor(machineId).withLock { blobs.delete(machineId) }
    }
}
