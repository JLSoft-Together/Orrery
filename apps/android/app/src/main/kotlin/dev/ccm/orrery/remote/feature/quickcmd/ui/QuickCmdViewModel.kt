package dev.ccm.orrery.remote.feature.quickcmd.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.prompts.api.SavedPrompt
import dev.ccm.orrery.remote.feature.quickcmd.data.QuickPinStore
import dev.ccm.orrery.remote.feature.quickcmd.domain.expandCommand
import dev.ccm.orrery.remote.feature.quickcmd.domain.quickValues
import dev.ccm.orrery.remote.feature.quickcmd.domain.togglePin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update

data class QuickAsk(val command: SavedPrompt, val missing: List<String>, val values: Map<String, String> = emptyMap()) {
    val complete: Boolean
        get() = missing.all { !values[it].isNullOrBlank() }
}

class QuickCmdViewModel(
    val machineId: String,
    private val pinStore: QuickPinStore,
) : ViewModel() {
    private val askFlow = MutableStateFlow<QuickAsk?>(null)
    private val remembered = HashMap<String, String>()
    private var branch: String? = null

    val pins: StateFlow<Set<String>> = pinStore.observe(machineId).stateIn(viewModelScope, SharingStarted.Eagerly, emptySet())

    val ask: StateFlow<QuickAsk?> = askFlow.asStateFlow()

    fun setBranch(value: String?) {
        branch = value
    }

    fun togglePin(id: String) = pinStore.write(machineId, togglePin(pins.value, id))

    fun prepare(command: SavedPrompt): String? {
        val values = quickValues(branch, remembered)
        val expansion = expandCommand(command.insertText, values)
        if (expansion.missing.isEmpty()) return expansion.text
        askFlow.value = QuickAsk(command, expansion.missing, expansion.missing.associateWith { remembered[it].orEmpty() })
        return null
    }

    fun fill(name: String, value: String) = askFlow.update { ask -> ask?.copy(values = ask.values + (name to value)) }

    fun cancelAsk() {
        askFlow.value = null
    }

    fun confirmAsk(): String? {
        val ask = askFlow.value ?: return null
        if (!ask.complete) return null
        remembered += ask.values.mapValues { it.value.trim() }
        val text = expandCommand(ask.command.insertText, quickValues(branch, remembered)).text
        askFlow.value = null
        return text
    }
}
