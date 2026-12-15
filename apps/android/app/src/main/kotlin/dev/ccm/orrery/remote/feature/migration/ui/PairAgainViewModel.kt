package dev.ccm.orrery.remote.feature.migration.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.migration.domain.MigrationReason
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

enum class RepairCause { KeyMissing, Unsupported, Missing, Unreadable }

fun repairCause(reason: String?): RepairCause = when (reason) {
    MigrationReason.KEY_MISSING -> RepairCause.KeyMissing
    MigrationReason.UNSUPPORTED -> RepairCause.Unsupported
    MigrationReason.EMPTY -> RepairCause.Missing
    else -> RepairCause.Unreadable
}

data class PairAgainState(val cause: RepairCause, val machines: List<String>?, val busy: Boolean = false)

class PairAgainViewModel(
    reason: String?,
    private val loadMachines: suspend () -> List<String>,
    private val acknowledge: suspend () -> Unit,
) : ViewModel() {
    private val _state = MutableStateFlow(PairAgainState(repairCause(reason), machines = null))
    val state: StateFlow<PairAgainState> = _state.asStateFlow()

    init {
        viewModelScope.launch {
            val names = quietly(emptyList()) { loadMachines() }
            _state.value = _state.value.copy(machines = names)
        }
    }

    fun pairAgain(then: () -> Unit) {
        if (_state.value.busy) return
        _state.value = _state.value.copy(busy = true)
        viewModelScope.launch {
            quietly(Unit) { acknowledge() }
            _state.value = _state.value.copy(busy = false)
            then()
        }
    }

    private suspend fun <T> quietly(fallback: T, block: suspend () -> T): T =
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fallback
        }
}
