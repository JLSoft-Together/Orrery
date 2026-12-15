package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.runtime.Immutable
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import dev.ccm.orrery.remote.feature.settings.domain.PairedRow
import dev.ccm.orrery.remote.feature.settings.domain.SettingsSource
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

@Immutable
data class SettingsUiState(
    val look: LookPrefs = LookPrefs(),
    val machines: List<PairedRow> = emptyList(),
    val forgetTarget: PairedRow? = null,
)

class SettingsViewModel(private val machineId: String, private val source: SettingsSource) : ViewModel() {
    private val forgetTarget = MutableStateFlow<String?>(null)

    val state: StateFlow<SettingsUiState> = combine(source.look, source.machines(machineId), forgetTarget) { look, machines, target ->
        SettingsUiState(look, machines, machines.firstOrNull { it.id == target })
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), SettingsUiState())

    fun setTheme(value: String) = source.setTheme(value)

    fun setLanguage(value: String) = source.setLanguage(value)

    fun setFollowDesktop(value: Boolean) = source.setFollowDesktop(value)

    fun setTextScale(value: Float) {
        viewModelScope.launch { source.setTextScale(value) }
    }

    fun askForget(id: String) = forgetTarget.update { id }

    fun cancelForget() = forgetTarget.update { null }

    fun confirmForget(onCurrentForgotten: () -> Unit) {
        val id = forgetTarget.value ?: return
        forgetTarget.value = null
        viewModelScope.launch {
            source.forget(id)
            if (id == machineId) onCurrentForgotten()
        }
    }

    private companion object {
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}
