package dev.ccm.orrery.remote.feature.push.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.push.domain.PushResult
import dev.ccm.orrery.remote.feature.push.engine.PushService
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class PushViewModel(
    private val machineId: String,
    private val service: PushService,
    private val clockLabel: (Long) -> String,
) : ViewModel() {
    private val busy = MutableStateFlow(false)
    private val note = MutableStateFlow<Int?>(null)
    private val askPause = MutableStateFlow(false)

    val ui: StateFlow<PushUi> = combine(service.state, busy, note, askPause) { s, b, n, a ->
        PushUi(s, b, n, a, s.pausedUntil?.let(clockLabel))
    }.stateIn(viewModelScope, SharingStarted.Eagerly, PushUi(service.state.value))

    init {
        viewModelScope.launch { service.refreshPermission() }
    }

    fun setEnabled(on: Boolean) {
        if (busy.value) return
        busy.value = true
        note.value = null
        viewModelScope.launch {
            try {
                note.value = when (service.setEnabled(on, machineId)) {
                    PushResult.Denied -> R.string.push_denied
                    PushResult.Unavailable -> R.string.push_unavailable
                    else -> null
                }
            } finally {
                busy.value = false
            }
        }
    }

    fun setGroup(group: String, on: Boolean) {
        viewModelScope.launch { service.setGroup(group, on) }
    }

    fun setContent(on: Boolean) {
        viewModelScope.launch { service.setContent(on) }
    }

    fun askPause() {
        askPause.value = true
    }

    fun cancelPause() {
        askPause.value = false
    }

    fun pause() {
        askPause.value = false
        viewModelScope.launch { service.pauseOneHour() }
    }

    fun resume() {
        viewModelScope.launch { service.resumeNow() }
    }
}
