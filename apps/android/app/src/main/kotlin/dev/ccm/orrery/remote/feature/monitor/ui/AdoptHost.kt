package dev.ccm.orrery.remote.feature.monitor.ui

import dev.ccm.orrery.remote.feature.monitor.domain.AdoptCall
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptController
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

private class OpenAdopt(val controller: AdoptController, val scope: CoroutineScope)

@OptIn(ExperimentalCoroutinesApi::class)
class AdoptHost(private val call: AdoptCall, private val scope: CoroutineScope) {
    private val open = MutableStateFlow<OpenAdopt?>(null)

    val state: StateFlow<AdoptState?> = open
        .flatMapLatest { it?.controller?.state ?: flowOf(null) }
        .stateIn(scope, SharingStarted.Eagerly, null)

    fun open(terminalId: String, title: String) {
        close()
        val child = CoroutineScope(scope.coroutineContext + SupervisorJob(scope.coroutineContext[Job]))
        val controller = AdoptController(call, terminalId, title, child)
        open.value = OpenAdopt(controller, child)
        child.launch { controller.start() }
    }

    fun confirm() {
        val current = open.value ?: return
        current.scope.launch { current.controller.confirm() }
    }

    fun cancel() {
        val current = open.value ?: return
        current.scope.launch { current.controller.cancel() }
    }

    fun close() {
        val current = open.value ?: return
        open.value = null
        current.scope.cancel()
    }
}

class AdoptActions(
    val onConfirm: () -> Unit,
    val onCancel: () -> Unit,
    val onClose: () -> Unit,
)

fun AdoptHost.actions(): AdoptActions = AdoptActions(onConfirm = ::confirm, onCancel = ::cancel, onClose = ::close)
