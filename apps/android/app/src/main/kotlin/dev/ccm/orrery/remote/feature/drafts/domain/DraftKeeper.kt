package dev.ccm.orrery.remote.feature.drafts.domain

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

const val DRAFT_DEBOUNCE_MILLIS = 300L
const val DRAFT_MAX_AGE_MILLIS = 30L * 24 * 60 * 60 * 1000

interface DraftStore {
    suspend fun load(machineId: String, paneKey: String): String?

    suspend fun save(machineId: String, paneKey: String, text: String)

    suspend fun delete(machineId: String, paneKey: String)

    suspend fun prune(beforeMillis: Long)
}

class DraftKeeper(
    private val store: DraftStore,
    private val scope: CoroutineScope,
    private val debounceMillis: Long = DRAFT_DEBOUNCE_MILLIS,
) {
    private val lock = Any()
    private val io = Mutex()
    private val jobs = HashMap<String, Job>()
    private val pending = HashMap<String, String>()
    private val held = HashSet<String>()

    suspend fun restore(machineId: String, paneKey: String): String? {
        val key = key(machineId, paneKey)
        val inMemory = synchronized(lock) {
            held -= key
            pending[key]
        }
        if (inMemory != null) return inMemory.takeIf { it.isNotBlank() }
        return io.withLock { store.load(machineId, paneKey) }?.takeIf { it.isNotBlank() }
    }

    fun update(machineId: String, paneKey: String, text: String) {
        val key = key(machineId, paneKey)
        synchronized(lock) {
            if (text.isBlank() && key in held) return
            pending[key] = text
            jobs[key]?.cancel()
            jobs[key] = scope.launch {
                delay(debounceMillis)
                write(machineId, paneKey)
            }
        }
    }

    fun flush(machineId: String, paneKey: String) {
        val key = key(machineId, paneKey)
        val has = synchronized(lock) {
            jobs.remove(key)?.cancel()
            key in pending
        }
        if (has) scope.launch { write(machineId, paneKey) }
    }

    fun hold(machineId: String, paneKey: String) {
        val key = key(machineId, paneKey)
        synchronized(lock) {
            held += key
            jobs.remove(key)?.cancel()
        }
        scope.launch { write(machineId, paneKey) }
    }

    fun delivered(machineId: String, paneKey: String) {
        val key = key(machineId, paneKey)
        synchronized(lock) {
            held -= key
            jobs.remove(key)?.cancel()
            pending.remove(key)
        }
        scope.launch { io.withLock { store.delete(machineId, paneKey) } }
    }

    fun failed(machineId: String, paneKey: String) {
        synchronized(lock) { held -= key(machineId, paneKey) }
    }

    suspend fun prune(nowMillis: Long) {
        io.withLock { store.prune(nowMillis - DRAFT_MAX_AGE_MILLIS) }
    }

    private suspend fun write(machineId: String, paneKey: String) {
        val key = key(machineId, paneKey)
        val text = synchronized(lock) { pending[key] } ?: return
        io.withLock {
            if (synchronized(lock) { pending[key] } != text) return
            if (text.isBlank()) store.delete(machineId, paneKey) else store.save(machineId, paneKey, text)
        }
    }

    private fun key(machineId: String, paneKey: String) = "$machineId\u0000$paneKey"
}
