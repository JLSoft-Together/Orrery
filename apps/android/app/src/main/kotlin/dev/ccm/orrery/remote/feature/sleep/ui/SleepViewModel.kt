package dev.ccm.orrery.remote.feature.sleep.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import dev.ccm.orrery.remote.feature.sleep.engine.SleepController
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

class SleepViewModel(private val controller: SleepController) : ViewModel() {
    val config: StateFlow<SleepConfig> = controller.config

    init {
        viewModelScope.launch { controller.sync() }
    }

    fun update(next: SleepConfig) {
        viewModelScope.launch { controller.update(next) }
    }
}
