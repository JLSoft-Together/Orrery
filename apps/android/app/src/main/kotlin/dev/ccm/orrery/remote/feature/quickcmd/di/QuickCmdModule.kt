package dev.ccm.orrery.remote.feature.quickcmd.di

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.api.PromptsSource
import dev.ccm.orrery.remote.feature.prompts.api.promptsViewModel
import dev.ccm.orrery.remote.feature.quickcmd.api.QuickCmdEntry
import dev.ccm.orrery.remote.feature.quickcmd.data.QuickPinStore
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickCmdHost
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickCmdViewModel

class QuickCmdModule(private val prompts: PromptsSource, private val pins: QuickPinStore) : QuickCmdEntry {
    @Composable
    override fun Bar(
        machineId: String,
        paneKey: String,
        root: String?,
        branch: String?,
        enabled: Boolean,
        onRun: (String) -> Boolean,
        onToast: (UiText) -> Unit,
        modifier: Modifier,
    ) {
        val promptsVm = promptsViewModel(machineId, paneKey, prompts)
        val quickVm: QuickCmdViewModel = viewModel(
            key = "quick-$machineId",
            factory = viewModelFactory { initializer { QuickCmdViewModel(machineId, pins) } },
        )
        QuickCmdHost(promptsVm, quickVm, root, branch, enabled, onRun, onToast, modifier)
    }
}
