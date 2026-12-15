package dev.ccm.orrery.remote.feature.prompts.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.prompts.domain.KIND_COMMAND
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt

class PromptStripActions(
    val onAdd: () -> Unit,
    val onRetry: () -> Unit,
    val onInsert: (SavedPrompt) -> Unit,
    val onActions: (SavedPrompt) -> Unit,
)

@Composable
fun PromptStripContent(ui: PromptsUi, enabled: Boolean, actions: PromptStripActions, modifier: Modifier = Modifier) {
    if (!ui.available || ui.status == PromptsStatus.Loading) return
    val failed = ui.status == PromptsStatus.Failed
    val description = stringResource(R.string.prompts_strip)
    LazyRow(
        modifier = modifier.fillMaxWidth().padding(bottom = 8.dp).semantics { contentDescription = description }.testTag("prompt-strip"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        item(key = "add") {
            OrreryFilterChip(
                label = stringResource(R.string.prompts_add),
                selected = false,
                onClick = actions.onAdd,
                enabled = enabled && !failed,
                leading = { Icon(Icons.Rounded.Add, contentDescription = null, tint = Orrery.colors.accentInk) },
                modifier = Modifier.testTag("prompt-add"),
            )
        }
        if (failed) {
            item(key = "retry") {
                OrreryFilterChip(
                    label = stringResource(R.string.prompts_retry),
                    selected = false,
                    onClick = actions.onRetry,
                    leading = { Icon(Icons.Rounded.Refresh, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    modifier = Modifier.widthIn(max = 280.dp).testTag("prompt-retry"),
                )
            }
        }
        items(ui.list.items.filter { it.kind != KIND_COMMAND }, key = { it.id }) { prompt ->
            OrreryFilterChip(
                label = prompt.title,
                selected = prompt.local,
                onClick = { actions.onInsert(prompt) },
                enabled = enabled,
                onLongClick = { actions.onActions(prompt) },
                modifier = Modifier.widthIn(max = 220.dp).testTag("prompt-chip-${prompt.id}"),
            )
        }
        if (ui.list.hidden > 0) item(key = "hidden") { StripNote(stringResource(R.string.prompts_hidden, ui.list.hidden)) }
        if (ui.list.more > 0) item(key = "more") { StripNote(stringResource(R.string.prompts_more, ui.list.more)) }
    }
}

@Composable
private fun StripNote(text: String) {
    Row(Modifier.padding(horizontal = 4.dp)) {
        Text(text = text, style = Orrery.type.caption.copy(color = Orrery.colors.inkFaint))
    }
}

private sealed interface Sheet {
    data object None : Sheet

    data class Editor(val prompt: SavedPrompt?) : Sheet

    data class Actions(val prompt: SavedPrompt) : Sheet

    data class Delete(val prompt: SavedPrompt) : Sheet
}

@Composable
fun PromptStrip(
    vm: PromptsViewModel,
    root: String?,
    enabled: Boolean,
    onInsert: (String) -> Boolean,
    onToast: (UiText) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val toast by rememberUpdatedState(onToast)
    val insert by rememberUpdatedState(onInsert)
    LaunchedEffect(vm) { vm.runner.toasts.collect { toast(it.text) } }
    var sheet by remember { mutableStateOf<Sheet>(Sheet.None) }
    val actions = remember(vm) {
        PromptStripActions(
            onAdd = { if (vm.requireWrite()) sheet = Sheet.Editor(null) },
            onRetry = vm::load,
            onInsert = { prompt ->
                if (!insert(prompt.insertText)) {
                    toast(UiText.Res(R.string.prompts_too_long))
                } else if (prompt.missing.isNotEmpty()) {
                    toast(UiText.Res(R.string.prompts_missing, listOf(prompt.missing.joinToString(", "))))
                }
            },
            onActions = { prompt -> if (vm.requireWrite()) sheet = Sheet.Actions(prompt) },
        )
    }
    PromptStripContent(ui, enabled, actions, modifier)
    when (val current = sheet) {
        Sheet.None -> Unit
        is Sheet.Editor -> PromptEditorSheet(
            prompt = current.prompt,
            root = root,
            onSave = { draft -> vm.save(draft) },
            onDismiss = { sheet = Sheet.None },
        )
        is Sheet.Actions -> PromptActionsSheet(
            prompt = current.prompt,
            onEdit = { sheet = Sheet.Editor(current.prompt) },
            onDelete = { sheet = Sheet.Delete(current.prompt) },
            onDismiss = { sheet = Sheet.None },
        )
        is Sheet.Delete -> PromptDeleteDialog(
            onConfirm = {
                sheet = Sheet.None
                vm.delete(current.prompt.id)
            },
            onDismiss = { sheet = Sheet.None },
        )
    }
}
