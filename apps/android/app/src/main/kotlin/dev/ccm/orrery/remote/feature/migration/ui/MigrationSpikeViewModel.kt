package dev.ccm.orrery.remote.feature.migration.ui

import android.util.Log
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.migration.di.MigrationModule
import dev.ccm.orrery.remote.feature.migration.domain.MigrationReport
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

sealed interface MigrationUiState {
    data object Loading : MigrationUiState
    data class Ready(val report: MigrationReport) : MigrationUiState
}

class MigrationSpikeViewModel(private val module: MigrationModule) : ViewModel() {
    private val _state = MutableStateFlow<MigrationUiState>(MigrationUiState.Loading)
    val state: StateFlow<MigrationUiState> = _state.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        _state.value = MigrationUiState.Loading
        viewModelScope.launch {
            val report = module.inspect()
            Log.i(TAG, report.toString())
            _state.value = MigrationUiState.Ready(report)
        }
    }

    private companion object {
        const val TAG = "OrreryMigration"
    }
}
