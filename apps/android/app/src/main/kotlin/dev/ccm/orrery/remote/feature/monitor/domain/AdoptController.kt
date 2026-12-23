package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.transformLatest
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

enum class AdoptPhase { Starting, Ask, Confirming, Waiting, Opened, Failed, Canceled }

data class AdoptState(
    val terminalId: String,
    val title: String,
    val phase: AdoptPhase = AdoptPhase.Starting,
    val offer: AdoptOffer? = null,
    val flow: AdoptFlowInfo? = null,
    val error: String? = null,
) {
    val finished: Boolean
        get() = phase == AdoptPhase.Opened || phase == AdoptPhase.Failed || phase == AdoptPhase.Canceled

    val shownTitle: String
        get() = offer?.title ?: title
}

class AdoptController(
    private val call: AdoptCall,
    terminalId: String,
    title: String,
    private val scope: CoroutineScope,
    private val maxPollErrors: Int = 2,
) {
    private val current = MutableStateFlow(AdoptState(terminalId, title))
    private var cancelRequested = false
    private var poller: Job? = null

    val state: StateFlow<AdoptState> = current.asStateFlow()

    private fun set(phase: AdoptPhase, error: String? = null) {
        current.update { it.copy(phase = phase, error = error) }
    }

    suspend fun start() {
        set(AdoptPhase.Starting)
        when (val reply = call.call(adoptStartFields(current.value.terminalId), null)) {
            is AdoptReply.Err -> set(AdoptPhase.Failed, reply.code)
            is AdoptReply.Ok -> {
                val offer = AdoptOffer.parse(reply.body, current.value.terminalId)
                if (offer == null) {
                    set(AdoptPhase.Failed, INTERNAL)
                } else {
                    current.update { it.copy(offer = offer, phase = AdoptPhase.Ask, error = null) }
                }
            }
        }
    }

    suspend fun confirm() {
        val now = current.value
        val offer = now.offer ?: return
        if (now.phase != AdoptPhase.Ask) return
        set(AdoptPhase.Confirming)
        when (val reply = call.call(adoptConfirmFields(offer.terminalId, offer.stamp), null)) {
            is AdoptReply.Err -> set(AdoptPhase.Failed, reply.code)
            is AdoptReply.Ok -> {
                val flow = AdoptFlowInfo.parse(reply.body) ?: return set(AdoptPhase.Failed, INTERNAL)
                current.update { it.copy(flow = flow) }
                if (settle(flow)) return
                set(AdoptPhase.Waiting)
                poller = scope.launch { poll(flow.flow) }
            }
        }
    }

    private fun settle(flow: AdoptFlowInfo): Boolean = when (flow.stage) {
        AdoptStage.Open -> {
            set(AdoptPhase.Opened)
            true
        }
        AdoptStage.Canceled -> {
            set(AdoptPhase.Canceled)
            true
        }
        AdoptStage.Failed, AdoptStage.Unknown -> {
            set(AdoptPhase.Failed, flow.reason ?: INTERNAL)
            true
        }
        else -> false
    }

    private suspend fun poll(id: String) {
        var errors = 0
        while (current.value.phase == AdoptPhase.Waiting) {
            val reply = call.call(adoptWaitFields(id), ADOPT_WAIT_TIMEOUT_MS)
            if (current.value.phase != AdoptPhase.Waiting) return
            when (reply) {
                is AdoptReply.Ok -> {
                    errors = 0
                    val next = AdoptFlowInfo.parse(reply.body) ?: return set(AdoptPhase.Failed, INTERNAL)
                    current.update { it.copy(flow = next) }
                    if (settle(next)) return
                }
                is AdoptReply.Err -> {
                    errors++
                    if (reply.code != TIMEOUT || errors > maxPollErrors) return set(AdoptPhase.Failed, reply.code)
                }
            }
        }
    }

    suspend fun cancel() {
        val now = current.value
        if (now.phase == AdoptPhase.Ask) return set(AdoptPhase.Canceled)
        if (now.phase != AdoptPhase.Waiting || cancelRequested) return
        cancelRequested = true
        when (val reply = call.call(adoptCancelFields(now.flow?.flow, now.terminalId), null)) {
            is AdoptReply.Err -> {
                cancelRequested = false
                current.update { it.copy(error = reply.code) }
            }
            is AdoptReply.Ok -> {
                AdoptFlowInfo.parse(reply.body)?.let { flow -> current.update { it.copy(flow = flow) } }
                if (current.value.phase == AdoptPhase.Waiting) {
                    set(AdoptPhase.Canceled)
                    poller?.cancel()
                }
            }
        }
    }

    private companion object {
        const val INTERNAL = "internal"
        const val TIMEOUT = "timeout"
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
fun externalIdsFlow(input: Flow<MonitorInput>, role: Flow<DeviceRole>, call: AdoptCall): Flow<Set<String>> {
    val link = input
        .distinctUntilChanged { a, b -> a.snapshot === b.snapshot && a.link.status == b.link.status }
        .map { (it.link.status == LinkStatus.Ready) to terminalSignature(it.snapshot) }
        .distinctUntilChanged()
    return combine(link, role.map(::canAdopt).distinctUntilChanged()) { (ready, signature), allowed -> Triple(ready, signature, allowed) }
        .distinctUntilChanged()
        .transformLatest { (ready, _, allowed) ->
            if (!allowed) {
                emit(emptySet())
                return@transformLatest
            }
            if (!ready) return@transformLatest
            val reply = call.call(adoptListFields(), null)
            if (reply is AdoptReply.Ok) emit(parseExternalIds(reply.body))
        }
        .distinctUntilChanged()
}
