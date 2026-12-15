package dev.ccm.orrery.remote.feature.lock.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.lock.domain.AppLock
import dev.ccm.orrery.remote.feature.lock.domain.LockTimeout
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class LockSettingsViewModel(private val lock: AppLock) : ViewModel() {
    private val note = MutableStateFlow<Int?>(null)
    private val askTurnOff = MutableStateFlow(false)

    val state: StateFlow<LockControlsState> = combine(lock.state, note, askTurnOff) { s, n, ask ->
        LockControlsState(s.enabled, s.timeout, s.busy, n, ask)
    }.stateIn(viewModelScope, SharingStarted.Eagerly, lock.state.value.let { LockControlsState(it.enabled, it.timeout, it.busy) })

    fun setEnabled(value: Boolean) = change(enabled = value)

    fun setTimeout(value: LockTimeout) = change(timeout = value)

    private fun change(enabled: Boolean? = null, timeout: LockTimeout? = null) {
        viewModelScope.launch {
            note.value = null
            val outcome = lock.confirm()
            if (outcome == AuthOutcome.NotAvailable && enabled == false) {
                askTurnOff.value = true
                return@launch
            }
            note.value = when (outcome) {
                AuthOutcome.Success -> if (lock.apply(enabled = enabled, timeout = timeout)) null else R.string.lock_save_failed
                AuthOutcome.NotAvailable -> R.string.lock_no_credentials
                AuthOutcome.Cancelled -> R.string.lock_cancelled
                AuthOutcome.Failed -> R.string.lock_failed
            }
        }
    }

    fun confirmTurnOff() {
        askTurnOff.value = false
        viewModelScope.launch {
            if (!lock.turnOffWithoutAuth()) note.value = R.string.lock_failed
        }
    }

    fun cancelTurnOff() {
        askTurnOff.value = false
    }
}
