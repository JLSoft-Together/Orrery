package dev.ccm.orrery.remote.feature.prompts.di

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.api.PromptsEntry
import dev.ccm.orrery.remote.feature.prompts.data.PromptsSource
import dev.ccm.orrery.remote.feature.prompts.data.RemotePromptsSource
import dev.ccm.orrery.remote.feature.prompts.ui.PromptStrip
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class PromptsModule(host: RemoteHost, machines: MachineRepository) : PromptsEntry {
    val source: PromptsSource = RemotePromptsSource(host, machines)

    @Composable
    override fun Strip(
        machineId: String,
        paneKey: String,
        root: String?,
        enabled: Boolean,
        onInsert: (String) -> Boolean,
        onToast: (UiText) -> Unit,
        modifier: Modifier,
    ) {
        val vm: PromptsViewModel = viewModel(
            key = "prompts-$machineId-$paneKey",
            factory = viewModelFactory { initializer { PromptsViewModel(machineId, paneKey, source) } },
        )
        PromptStrip(vm, root, enabled, onInsert, onToast, modifier)
    }
}
