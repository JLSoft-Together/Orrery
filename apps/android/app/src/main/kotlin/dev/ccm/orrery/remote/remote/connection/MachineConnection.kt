package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.PhoneIdentity
import dev.ccm.orrery.remote.remote.session.RemoteSession
import dev.ccm.orrery.remote.remote.session.SessionHandshakeInput
import dev.ccm.orrery.remote.remote.session.runSessionHandshake
import dev.ccm.orrery.remote.remote.session.stringOf
import dev.ccm.orrery.remote.remote.wire.PtyChunk
import dev.ccm.orrery.remote.remote.wire.PtyFeed
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlin.coroutines.ContinuationInterceptor
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class MachineConnection(
    val machineId: String,
    private val deps: ConnectionDeps,
    private val scope: CoroutineScope,
) {
    private val dispatcher: CoroutineDispatcher = scope.coroutineContext[ContinuationInterceptor] as? CoroutineDispatcher ?: Dispatchers.Default
    private val stateFlow = MutableStateFlow(LinkState())
    private val rttFlow = MutableSharedFlow<Long>(extraBufferCapacity = BUFFER)
    private val eventFlow = MutableSharedFlow<JsonObject>(extraBufferCapacity = BUFFER)
    private val ptyFlow = MutableSharedFlow<PtyChunk>(extraBufferCapacity = BUFFER)
    private val ptyFeedFlow = MutableSharedFlow<PtyFeed>(extraBufferCapacity = BUFFER)
    private val sessionFlow = MutableSharedFlow<RemoteSession>(extraBufferCapacity = 4)
    private val backoff = BackoffGate(scope)
    private var current: RemoteSession? = null
    private var forwarders: List<Job> = emptyList()
    private var networkJob: Job? = null
    private var keepaliveJob: Job? = null
    private var backgroundJob: Job? = null
    private var generation = 0
    private var failures = 0
    private var skipDelay = false
    private var suspended = false
    private var lastNetwork: String? = null
    private var hint = LinkReason.None

    internal var onTransition: ((LinkState) -> Unit)? = null

    val state: LinkState
        get() = stateFlow.value

    val states: StateFlow<LinkState> = stateFlow.asStateFlow()

    val rtt: SharedFlow<Long> = rttFlow.asSharedFlow()

    val events: SharedFlow<JsonObject> = eventFlow.asSharedFlow()

    val pty: SharedFlow<PtyChunk> = ptyFlow.asSharedFlow()

    val ptyFeed: SharedFlow<PtyFeed> = ptyFeedFlow.asSharedFlow()

    val readySessions: SharedFlow<RemoteSession> = sessionFlow.asSharedFlow()

    val session: RemoteSession?
        get() = current

    val isReady: Boolean
        get() = state.status == LinkStatus.Ready && current != null

    private fun emit(next: LinkState) {
        if (next == stateFlow.value) return
        stateFlow.value = next
        onTransition?.invoke(next)
    }

    suspend fun connect() = withContext(dispatcher) {
        backgroundJob?.cancel()
        suspended = false
        val gen = ++generation
        backoff.wake()
        dropSession()
        failures = 0
        skipDelay = false
        hint = LinkReason.None
        watchNetwork()
        emit(LinkState(status = LinkStatus.Discovering))
        scope.launch { run(gen) }
        Unit
    }

    suspend fun disconnect() = withContext(dispatcher) {
        backgroundJob?.cancel()
        generation++
        backoff.wake()
        dropSession()
        networkJob?.cancel()
        networkJob = null
        emit(LinkState(status = LinkStatus.Idle))
    }

    suspend fun dispose() = disconnect()

    fun goBackground() {
        scope.launch {
            if (suspended) return@launch
            backgroundJob?.cancel()
            backgroundJob = scope.launch {
                delay(deps.config.backgroundGraceMillis)
                suspended = true
                generation++
                backoff.wake()
                dropSession()
                emit(LinkState(status = LinkStatus.Idle, reason = LinkReason.Background))
            }
        }
    }

    suspend fun goForeground() = withContext(dispatcher) {
        backgroundJob?.cancel()
        if (suspended) {
            connect()
            return@withContext
        }
        if (state.isTerminal || state.status == LinkStatus.Idle) return@withContext
        val live = current
        if (live == null || live.isClosed) {
            skipDelay = true
            failures = 0
            backoff.wake()
            return@withContext
        }
        refresh()
    }

    fun retryNow() {
        scope.launch {
            if (suspended || state.isTerminal || state.status == LinkStatus.Idle || current != null) return@launch
            failures = 0
            if (!backoff.wake()) skipDelay = true
        }
    }

    suspend fun refresh() = withContext(dispatcher) {
        val live = current ?: return@withContext
        try {
            live.request("resync")
            live.request("ws.get")
        } catch (error: RemoteCommandException) {
            if (error.code == "timeout" || error.code == "offline") {
                skipDelay = true
                dropSession()
            }
        }
    }

    private fun watchNetwork() {
        if (networkJob != null) return
        networkJob = scope.launch { deps.network.changes().collect { onNetwork(it) } }
    }

    private fun onNetwork(signature: String) {
        val previous = lastNetwork
        lastNetwork = signature
        if (previous == null || previous == signature) return
        if (suspended || state.isTerminal || state.status == LinkStatus.Idle) return
        if (signature == NETWORK_NONE) {
            hint = LinkReason.NetworkLost
            if (current != null) scope.launch { dropSession() }
            emit(state.copy(status = LinkStatus.Reconnecting, reason = LinkReason.NetworkLost))
            return
        }
        skipDelay = true
        failures = 0
        if (current != null) scope.launch { dropSession() } else backoff.wake()
    }

    private fun clearSession() {
        keepaliveJob?.cancel()
        keepaliveJob = null
        current = null
        forwarders.forEach { it.cancel() }
        forwarders = emptyList()
    }

    private suspend fun dropSession() {
        val live = current
        clearSession()
        if (live != null && !live.isClosed) live.close()
    }

    private suspend fun run(gen: Int) {
        while (gen == generation) {
            val attempt = attempt(gen)
            if (gen != generation) {
                attempt.session?.close()
                return
            }
            val live = attempt.session
            if (live != null) {
                failures = 0
                val code = live.closed.await()
                if (gen != generation) return
                clearSession()
                val next = classify(code, live.viaRelay)
                if (next.isTerminal) return emit(next)
                failures = 1
                emit(next.copy(attempt = failures))
            } else {
                val next = attempt.state ?: LinkState()
                if (next.isTerminal) return emit(next)
                failures += 1
                emit(next.copy(attempt = failures))
            }
            val wait = LinkRules.retryDelay(deps.config, failures, state.reason, skipDelay)
            skipDelay = false
            if (wait > 0) {
                emit(state.copy(retryInMillis = wait, retrySetAtMillis = deps.clock.nowMillis()))
                backoff.pause(wait)
                if (gen != generation) return
            }
            emit(state.copy(status = LinkStatus.Discovering, retryInMillis = null, retrySetAtMillis = null))
        }
    }

    private fun classify(code: Int?, viaRelay: Boolean): LinkState {
        val reason = hint
        hint = LinkReason.None
        return LinkRules.classifyClose(code, viaRelay, reason, deps.config.proto)
    }

    private suspend fun attempt(gen: Int): ConnectAttempt {
        val machine = deps.machines.get(machineId)
            ?: return ConnectAttempt.failed(LinkState(status = LinkStatus.Offline, reason = LinkReason.NoRoute))
        if (machine.revoked) return ConnectAttempt.failed(LinkState(status = LinkStatus.Revoked))
        val identity = deps.keys.load()
        if (gen != generation) return ConnectAttempt.failed(LinkState())
        emit(state.copy(status = LinkStatus.Discovering, route = null))
        val route = openRoute(deps, machine, scope) { gen == generation }
        route.failure?.let { return ConnectAttempt.failed(it) }
        return handshake(gen, machine, identity, route.opened!!)
    }

    private suspend fun handshake(gen: Int, machine: Machine, identity: PhoneIdentity, opened: Opened): ConnectAttempt {
        emit(state.copy(status = LinkStatus.Handshaking, route = opened.route))
        val outcome = runSessionHandshake(
            SessionHandshakeInput(opened.socket, opened.route, machine, identity),
            deps.crypto,
            deps.machines,
            deps.config.handshakeTimeoutMillis,
            ::classify,
        )
        outcome.failure?.let { return ConnectAttempt.failed(it) }
        if (gen != generation) {
            opened.socket.close()
            return ConnectAttempt.failed(LinkState())
        }
        val live = RemoteSession(
            opened.socket,
            outcome.inbox!!,
            outcome.link!!,
            opened.route == LinkRoute.Relay,
            scope,
            deps.clock,
        )
        return bringUp(gen, machine, opened, live)
    }

    private suspend fun bringUp(gen: Int, machine: Machine, opened: Opened, live: RemoteSession): ConnectAttempt {
        current = live
        forwarders = listOf(
            scope.launch(start = CoroutineStart.UNDISPATCHED) { live.events.collect { onSessionEvent(it) } },
            scope.launch(start = CoroutineStart.UNDISPATCHED) { live.ptyOutput.collect { ptyFlow.emit(it) } },
            scope.launch(start = CoroutineStart.UNDISPATCHED) { live.ptyFeed.collect { ptyFeedFlow.emit(it) } },
        )
        live.start()
        val reply = try {
            sendHello(live, deps.config, deps.helloInfo.load())
        } catch (error: RemoteCommandException) {
            val offline = error.code == "offline"
            val code = if (offline) closeCodeAfterOffline(live) else null
            dropSession()
            return ConnectAttempt.failed(
                if (offline) classify(code, opened.route == LinkRoute.Relay) else LinkRules.helloFailure(error.code, opened.route, deps.config.proto),
            )
        }
        if (gen != generation) {
            live.close()
            return ConnectAttempt.failed(LinkState())
        }
        MachineUpdates.rememberRoute(deps.machines, machine, opened, reply)
        eventFlow.emit(JsonObject(reply + ("t" to JsonPrimitive("hello"))))
        emit(LinkState(status = LinkStatus.Ready, route = opened.route))
        keepaliveJob?.cancel()
        keepaliveJob = startKeepalive(scope, live, deps.config, deps.clock, { rttFlow.tryEmit(it) }, { hint = LinkReason.NetworkLost })
        sessionFlow.emit(live)
        return ConnectAttempt.ready(live)
    }

    private suspend fun onSessionEvent(event: JsonObject) {
        val type = event.stringOf("t")
        when (type) {
            "device.revoked" -> scope.launch { onRevoked() }
            "relay.token" -> event.stringOf("token")?.let { token ->
                scope.launch { MachineUpdates.storeRelayToken(deps.machines, machineId, token) }
            }
            else -> LinkRules.hintFor(type)?.let { hint = it }
        }
        eventFlow.emit(event)
    }

    private suspend fun onRevoked() {
        MachineUpdates.markRevoked(deps.machines, machineId)
        generation++
        backoff.wake()
        dropSession()
        emit(LinkState(status = LinkStatus.Revoked))
    }

    companion object {
        const val NETWORK_NONE = "none"
        private const val BUFFER = 256
    }
}

class ConnectAttempt private constructor(val session: RemoteSession?, val state: LinkState?) {
    companion object {
        fun ready(session: RemoteSession) = ConnectAttempt(session, null)

        fun failed(state: LinkState) = ConnectAttempt(null, state)
    }
}
