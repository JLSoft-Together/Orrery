package dev.ccm.orrery.remote.remote.host

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.cache.MachineCache
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.store.MachineStore
import dev.ccm.orrery.remote.remote.store.diffLive
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull

class MachineBundle(val connection: MachineConnection, val store: MachineStore, val pty: MachinePty, internal val job: Job)

class RemoteHost(
    val machines: MachineRepository,
    private val cache: MachineCache,
    private val scope: CoroutineScope,
    private val clock: AppClock,
    private val connectionFactory: (String) -> MachineConnection,
    private val releaseConnection: suspend (String) -> Unit = {},
    private val storeDispatcher: CoroutineDispatcher = Dispatchers.Default,
    private val ptyFactory: PtyFactory = { _, _ -> NoPty },
) {
    private val bundles = LinkedHashMap<String, MachineBundle>()
    private val bundlesFlow = MutableStateFlow<Map<String, MachineBundle>>(emptyMap())
    private val liveFlow = MutableStateFlow<Set<String>>(emptySet())
    private val lockedFlow = MutableStateFlow(false)
    private val liveOp = Mutex()
    private val lockOp = Mutex()
    private val peeking = mutableSetOf<String>()
    private var foreground = true

    val all: StateFlow<Map<String, MachineBundle>> = bundlesFlow.asStateFlow()
    val live: StateFlow<Set<String>> = liveFlow.asStateFlow()
    val locked: StateFlow<Boolean> = lockedFlow.asStateFlow()

    suspend fun init(): List<Machine> = machines.load()

    fun bundle(machineId: String): MachineBundle = synchronized(bundles) {
        bundles[machineId]?.let { return it }
        val connection = connectionFactory(machineId)
        val job = SupervisorJob(scope.coroutineContext[Job])
        val child = CoroutineScope(scope.coroutineContext + job)
        val pty = ptyFactory(connection, child)
        val store = MachineStore(
            machineId = machineId,
            commander = { type, fields ->
                val session = connection.session ?: throw RemoteCommandException("offline")
                session.request(type, fields)
            },
            cache = cache,
            tailsSource = pty::tails,
            clock = clock,
            scope = child,
            workDispatcher = storeDispatcher,
        )
        child.launch(start = CoroutineStart.UNDISPATCHED) { connection.events.collect { store.accept(it) } }
        child.launch(start = CoroutineStart.UNDISPATCHED) { connection.states.collect { store.onLink(it) } }
        val created = MachineBundle(connection, store, pty, job)
        bundles[machineId] = created
        bundlesFlow.value = bundles.toMap()
        created
    }

    fun find(machineId: String): MachineBundle? = synchronized(bundles) { bundles[machineId] }

    suspend fun start(machineId: String) {
        val entry = bundle(machineId)
        entry.store.restoreFromCache()
        liveFlow.value = liveFlow.value + machineId
        if (foreground && !lockedFlow.value) entry.connection.connect()
    }

    suspend fun startAll(live: Set<String>? = null) {
        val usable = machines.all.filter { !it.revoked }
        val wanted = live ?: setOfNotNull(usable.firstOrNull()?.id)
        for (machine in usable) {
            if (machine.id in wanted) start(machine.id) else bundle(machine.id).store.restoreFromCache()
        }
    }

    suspend fun setLive(next: Set<String>) = liveOp.withLock {
        val diff = diffLive(liveFlow.value, next)
        if (diff.isEmpty) return@withLock
        liveFlow.value = next.toSet()
        for (id in diff.disconnect) {
            val entry = find(id) ?: continue
            if (synchronized(peeking) { id in peeking }) continue
            entry.pty.suspendAll()
            entry.connection.disconnect()
        }
        if (!foreground || lockedFlow.value) return@withLock
        for (id in diff.connect) {
            if (id !in liveFlow.value) continue
            val entry = bundle(id)
            entry.connection.connect()
            entry.pty.resumeAll()
        }
    }

    suspend fun peek(machineId: String, timeoutMillis: Long = PEEK_TIMEOUT_MILLIS, onFresh: (suspend () -> Unit)? = null) {
        if (machineId in liveFlow.value || !foreground || lockedFlow.value) return
        if (!synchronized(peeking) { peeking.add(machineId) }) return
        val entry = bundle(machineId)
        try {
            entry.connection.connect()
            val fresh = withTimeoutOrNull(timeoutMillis) {
                entry.store.view.first { !it.stale && !it.fromCache }
            }
            if (fresh != null) onFresh?.invoke()
        } finally {
            synchronized(peeking) { peeking.remove(machineId) }
            if (machineId !in liveFlow.value && find(machineId) === entry) {
                entry.pty.suspendAll()
                entry.connection.disconnect()
            }
        }
    }

    suspend fun forget(machineId: String) {
        liveFlow.value = liveFlow.value - machineId
        val entry = synchronized(bundles) { bundles.remove(machineId).also { bundlesFlow.value = bundles.toMap() } }
        if (entry != null) {
            val session = entry.connection.session
            if (session != null && !session.isClosed) {
                runCatching { session.request("push.unregister") }.onFailure { if (it is kotlinx.coroutines.CancellationException) throw it }
            }
            entry.pty.dispose()
            entry.connection.dispose()
            entry.store.dispose()
            entry.job.cancelAndJoin()
            releaseConnection(machineId)
        }
        machines.remove(machineId)
        cache.delete(machineId)
    }

    suspend fun setForeground(value: Boolean) {
        if (foreground == value) return
        foreground = value
        if (lockedFlow.value) return
        for (id in liveFlow.value) {
            val entry = find(id) ?: continue
            if (value) {
                entry.connection.goForeground()
                entry.pty.resumeAll()
            } else {
                entry.pty.suspendAll()
                entry.connection.goBackground()
            }
        }
    }

    suspend fun setLocked(value: Boolean) = lockOp.withLock {
        if (lockedFlow.value == value) return@withLock
        lockedFlow.value = value
        for (id in liveFlow.value) {
            val entry = find(id) ?: continue
            if (value) {
                entry.connection.disconnect()
                entry.pty.suspendAll()
            } else if (foreground) {
                entry.connection.connect()
                entry.pty.resumeAll()
            }
        }
    }

    suspend fun dispose() {
        val entries = synchronized(bundles) { bundles.values.toList().also { bundles.clear(); bundlesFlow.value = emptyMap() } }
        for (entry in entries) {
            entry.pty.dispose()
            entry.connection.dispose()
            entry.store.dispose()
            entry.job.cancelAndJoin()
        }
    }

    companion object {
        const val PEEK_TIMEOUT_MILLIS = 12_000L
    }
}
