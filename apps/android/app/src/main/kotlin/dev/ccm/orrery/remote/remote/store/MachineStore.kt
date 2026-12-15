package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.remote.cache.CacheEntry
import dev.ccm.orrery.remote.remote.cache.MachineCache
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.wire.Commander
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val CONFIRM_TTL_MILLIS = 60_000L
const val SAVE_DELAY_MILLIS = 2_000L

class MachineStore(
    val machineId: String,
    private val commander: Commander,
    private val cache: MachineCache? = null,
    private val tailsSource: (() -> Map<String, ByteArray>)? = null,
    private val clock: AppClock = SystemClock,
    private val scope: CoroutineScope,
    private val confirmTtlMillis: Long = CONFIRM_TTL_MILLIS,
    private val saveDelayMillis: Long = SAVE_DELAY_MILLIS,
    private val workDispatcher: CoroutineDispatcher = Dispatchers.Default,
) {
    private val lock = Any()
    private var state = StoreState()
    private val confirmJobs = HashMap<String, Job>()
    private var saveJob: Job? = null
    private val mutableView = MutableStateFlow(state.view)
    private val mutableRole = MutableStateFlow(state.view.role)

    val view: StateFlow<MachineView> = mutableView.asStateFlow()

    val role: StateFlow<DeviceRole> = mutableRole.asStateFlow()

    @Volatile
    var cachedTails: Map<String, ByteArray> = emptyMap()
        private set

    fun hasCap(name: String): Boolean = mutableView.value.hasCap(name)

    fun handleEvent(event: JsonObject) {
        val effects = mutate { MachineReducer.reduce(it, event, clock.nowMillis()) }
        run(effects)
    }

    suspend fun accept(event: JsonObject) {
        withContext(workDispatcher) { handleEvent(event) }
    }

    fun onLink(link: LinkState) {
        if (link.isReady || mutableView.value.stale) return
        scope.launch(start = CoroutineStart.UNDISPATCHED) { flush() }
        mutate { Step(MachineReducer.markStale(it)) }
    }

    suspend fun restoreFromCache() {
        val entry = cache?.load(machineId) ?: return
        cachedTails = entry.tails
        mutate { Step(MachineReducer.restore(it, entry)) }
    }

    suspend fun resync() {
        try {
            commander("resync", null)
        } catch (e: CancellationException) {
            throw e
        } catch (e: RemoteCommandException) {
            mutate { Step(MachineReducer.resyncFailed(it, e.code)) }
        } catch (_: Exception) {
            mutate { Step(MachineReducer.resyncFailed(it, null)) }
        }
    }

    suspend fun answerConfirm(cid: String, ok: Boolean) {
        dropConfirm(cid)
        commander(
            "confirm.answer",
            buildJsonObject {
                put("cid", JsonPrimitive(cid))
                put("ok", JsonPrimitive(ok))
            },
        )
    }

    suspend fun flush() {
        cancelPendingSave()
        val target = cache ?: return
        val view = mutableView.value
        if (view.snapshot == null && view.workspace == null) return
        val tails = cachedTails + (tailsSource?.invoke() ?: emptyMap())
        target.save(
            machineId,
            CacheEntry(
                savedAt = view.updatedAt ?: clock.nowMillis(),
                seq = view.seq,
                wsRev = view.wsRev,
                snapshot = view.snapshot,
                workspace = view.workspace,
                hello = view.hello,
                tails = tails,
            ),
        )
    }

    suspend fun dispose() {
        synchronized(lock) {
            saveJob?.cancel()
            saveJob = null
            confirmJobs.values.forEach { it.cancel() }
            confirmJobs.clear()
        }
        flush()
    }

    private fun mutate(block: (StoreState) -> Step): List<StoreEffect> = synchronized(lock) {
        val step = block(state)
        if (step.state !== state) {
            state = step.state
            mutableView.value = state.view
            mutableRole.value = state.view.role
        }
        step.effects
    }

    private fun run(effects: List<StoreEffect>) {
        for (effect in effects) {
            when (effect) {
                StoreEffect.Resync -> scope.launch(start = CoroutineStart.UNDISPATCHED) { resync() }
                StoreEffect.WsGet -> scope.launch(start = CoroutineStart.UNDISPATCHED) { wsGet() }
                StoreEffect.Save -> scheduleSave()
                is StoreEffect.ArmConfirm -> armConfirm(effect.cid)
            }
        }
    }

    private suspend fun wsGet() {
        try {
            commander("ws.get", null)
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            mutate { Step(MachineReducer.wsGetFailed(it)) }
        }
    }

    private fun armConfirm(cid: String) {
        synchronized(lock) {
            confirmJobs.remove(cid)?.cancel()
            confirmJobs[cid] = scope.launch {
                delay(confirmTtlMillis)
                val self = currentCoroutineContext()[Job]
                synchronized(lock) { if (confirmJobs[cid] === self) confirmJobs.remove(cid) }
                mutate { Step(MachineReducer.dropConfirm(it, cid)) }
            }
        }
    }

    private fun dropConfirm(cid: String) {
        synchronized(lock) { confirmJobs.remove(cid)?.cancel() }
        mutate { Step(MachineReducer.dropConfirm(it, cid)) }
    }

    private fun scheduleSave() {
        if (cache == null) return
        synchronized(lock) {
            if (saveJob?.isActive == true) return
            saveJob = scope.launch {
                delay(saveDelayMillis)
                flush()
            }
        }
    }

    private suspend fun cancelPendingSave() {
        val self = currentCoroutineContext()[Job]
        val job = synchronized(lock) { saveJob.also { saveJob = null } }
        if (job != null && job !== self) job.cancel()
    }
}
