package dev.ccm.orrery.remote.feature.monitor.ui

import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.feature.monitor.domain.RenameTarget
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class RenameFlow(private val source: MonitorSource, private val scope: CoroutineScope) {
    private val target = MutableStateFlow<RenameTarget?>(null)
    private val outcomes = MutableSharedFlow<RenameOutcome>(extraBufferCapacity = 4)

    val current: StateFlow<RenameTarget?> = target.asStateFlow()
    val messages: SharedFlow<RenameOutcome> = outcomes.asSharedFlow()

    fun ask(terminalId: String, alias: String?) {
        if (!source.role.value.canFull) {
            outcomes.tryEmit(RenameOutcome.NeedFull)
            return
        }
        target.value = RenameTarget(terminalId, alias)
    }

    fun dismiss() {
        target.value = null
    }

    fun submit(alias: String) {
        val pending = target.value ?: return
        target.value = null
        scope.launch {
            val outcome = source.rename(pending.terminalId, alias.ifEmpty { null })
            if (outcome != RenameOutcome.Done) outcomes.emit(outcome)
        }
    }
}
