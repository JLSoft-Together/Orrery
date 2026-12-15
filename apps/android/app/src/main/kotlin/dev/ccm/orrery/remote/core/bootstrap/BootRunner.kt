package dev.ccm.orrery.remote.core.bootstrap

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

sealed interface BootState {
    data object Starting : BootState
    data object Ready : BootState
    data class Failed(val step: String) : BootState
}

class BootRunner(private val scope: CoroutineScope, private val steps: () -> List<BootStep>) {
    private val state = MutableStateFlow<BootState>(BootState.Starting)
    private var job: Job? = null

    val flow: StateFlow<BootState> = state.asStateFlow()

    @Synchronized
    fun start(): Job {
        job?.takeIf { it.isActive }?.let { return it }
        if (state.value == BootState.Ready) return job ?: Job().apply { complete() }
        state.value = BootState.Starting
        return scope.launch {
            val failed = runBootSteps(steps())
            state.value = if (failed == null) BootState.Ready else BootState.Failed(failed)
        }.also { job = it }
    }

    fun retry(): Job = start()
}
