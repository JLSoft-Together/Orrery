package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.pairing.domain.PairConfirmInfo
import dev.ccm.orrery.remote.feature.pairing.domain.PairConfirmRules
import dev.ccm.orrery.remote.feature.pairing.domain.PairGateway
import dev.ccm.orrery.remote.feature.pairing.domain.PairPaste
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequest
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.pairing.PairException
import dev.ccm.orrery.remote.remote.pairing.PairFailure
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

sealed interface PairPhase {
    data object Scanning : PairPhase

    data object Checking : PairPhase

    data class Confirm(val info: PairConfirmInfo) : PairPhase

    data object Invalid : PairPhase

    data object Closed : PairPhase

    data class Success(val machineId: String) : PairPhase
}

data class PairUiState(
    val phase: PairPhase = PairPhase.Scanning,
    val pairing: Boolean = false,
    val route: LinkRoute? = null,
    val failure: PairFailure? = null,
) {
    val canRetry: Boolean
        get() = failure != null && !pairing
}

class PairViewModel(private val gateway: PairGateway, private val request: PairRequest?) : ViewModel() {
    private val _state = MutableStateFlow(PairUiState(phase = if (request == null) PairPhase.Scanning else PairPhase.Checking))
    val state: StateFlow<PairUiState> = _state.asStateFlow()

    private var lastQr: String? = request?.qr

    init {
        if (request != null) prepareConfirm(request)
    }

    private fun prepareConfirm(request: PairRequest) {
        viewModelScope.launch {
            val info = gateway.decode(request.qr)
            if (info == null) {
                _state.value = PairUiState(phase = PairPhase.Invalid)
                return@launch
            }
            val phone = if (PairConfirmRules.needsSubnetCheck(request, info)) gateway.phoneAddresses() else null
            _state.value = PairUiState(phase = PairPhase.Confirm(PairConfirmRules.build(request, info, phone)))
        }
    }

    fun onScanned(text: String) {
        val current = _state.value
        if (current.phase != PairPhase.Scanning || current.pairing) return
        if (current.failure != null && text.trim() == lastQr) return
        pair(text.trim())
    }

    fun submitPaste(text: String): Boolean {
        if (_state.value.pairing) return true
        val qr = PairPaste.parse(text) ?: return false
        pair(qr)
        return true
    }

    fun confirm() {
        val current = _state.value
        val phase = current.phase as? PairPhase.Confirm ?: return
        if (phase.info.blocked) return
        request?.let { pair(it.qr) }
    }

    fun retry() {
        val qr = lastQr ?: return
        if (!_state.value.canRetry) return
        pair(qr)
    }

    fun cancel() {
        if (_state.value.pairing) return
        _state.update { it.copy(phase = PairPhase.Closed) }
    }

    fun dismissInvalid() {
        _state.update { it.copy(phase = PairPhase.Closed) }
    }

    private fun pair(qr: String) {
        if (_state.value.pairing) return
        lastQr = qr
        _state.update { it.copy(pairing = true, failure = null, route = null) }
        viewModelScope.launch {
            try {
                val machine = gateway.pair(qr) { route -> _state.update { it.copy(route = route) } }
                try {
                    gateway.onPaired(machine)
                } catch (error: CancellationException) {
                    throw error
                } catch (error: Exception) {
                    Unit
                }
                _state.update { it.copy(pairing = false, route = null, phase = PairPhase.Success(machine.id)) }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                val failure = (error as? PairException)?.failure ?: PairFailure.Network
                _state.update { it.copy(pairing = false, route = null, failure = failure) }
            }
        }
    }
}
