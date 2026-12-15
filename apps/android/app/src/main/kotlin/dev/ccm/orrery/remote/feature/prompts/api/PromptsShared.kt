package dev.ccm.orrery.remote.feature.prompts.api

import androidx.compose.runtime.Composable
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.feature.prompts.domain.KIND_COMMAND
import dev.ccm.orrery.remote.feature.prompts.ui.PromptActionsSheet
import dev.ccm.orrery.remote.feature.prompts.ui.PromptDeleteDialog
import dev.ccm.orrery.remote.feature.prompts.ui.PromptEditorSheet
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsStatus
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsUi

typealias SavedPrompt = dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt

typealias PromptsSource = dev.ccm.orrery.remote.feature.prompts.data.PromptsSource

typealias PromptsViewModel = dev.ccm.orrery.remote.feature.prompts.ui.PromptsViewModel

const val PROMPT_KIND_COMMAND = KIND_COMMAND

fun PromptsUi.showable(): Boolean = available && status != PromptsStatus.Loading

@Composable
fun promptsViewModel(machineId: String, paneKey: String, source: PromptsSource): PromptsViewModel = viewModel(
    key = "prompts-$machineId-$paneKey",
    factory = viewModelFactory { initializer { PromptsViewModel(machineId, paneKey, source) } },
)

@Composable
fun CommandEditorSheet(prompt: SavedPrompt?, root: String?, prompts: PromptsViewModel, onDismiss: () -> Unit) {
    PromptEditorSheet(prompt = prompt, root = root, onSave = { draft -> prompts.save(draft) }, onDismiss = onDismiss, kind = KIND_COMMAND)
}

@Composable
fun CommandActionsSheet(prompt: SavedPrompt, onEdit: () -> Unit, onDelete: () -> Unit, onDismiss: () -> Unit) {
    PromptActionsSheet(prompt, onEdit, onDelete, onDismiss)
}

@Composable
fun CommandDeleteDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    PromptDeleteDialog(onConfirm, onDismiss)
}
