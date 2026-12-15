package dev.ccm.orrery.remote.feature.prompts.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.prompts.domain.MAX_PROMPT_BODY
import dev.ccm.orrery.remote.feature.prompts.domain.MAX_PROMPT_TITLE
import dev.ccm.orrery.remote.feature.prompts.domain.PromptDraft
import dev.ccm.orrery.remote.feature.prompts.domain.SCOPE_ALL
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.prompts.domain.draftError
import dev.ccm.orrery.remote.feature.prompts.domain.promptFailureText
import dev.ccm.orrery.remote.feature.prompts.domain.PromptFailure
import dev.ccm.orrery.remote.feature.prompts.domain.scopeTarget
import kotlinx.coroutines.launch

@Composable
fun PromptActionsSheet(prompt: SavedPrompt, onEdit: () -> Unit, onDelete: () -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss) {
        Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = prompt.title,
                style = Orrery.type.title,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(start = 6.dp, top = 4.dp, bottom = 6.dp),
            )
            OrreryButton(
                label = stringResource(R.string.prompts_edit),
                onClick = onEdit,
                icon = Icons.Outlined.Edit,
                kind = ButtonKind.Secondary,
                modifier = Modifier.testTag("prompt-action-edit"),
            )
            OrreryButton(
                label = stringResource(R.string.prompts_delete),
                onClick = onDelete,
                icon = Icons.Outlined.Delete,
                kind = ButtonKind.Danger,
                modifier = Modifier.testTag("prompt-action-delete"),
            )
        }
    }
}

@Composable
fun PromptDeleteDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        title = stringResource(R.string.prompts_delete_title),
        body = stringResource(R.string.prompts_delete_body),
        confirmLabel = stringResource(R.string.prompts_delete),
        cancelLabel = stringResource(R.string.cancel),
        onConfirm = onConfirm,
        onDismiss = onDismiss,
        danger = true,
    )
}

@Composable
fun PromptEditorSheet(
    prompt: SavedPrompt?,
    root: String?,
    onSave: suspend (PromptDraft) -> UiText?,
    onDismiss: () -> Unit,
    kind: String? = null,
) {
    OrreryBottomSheet(onDismiss) {
        PromptEditorBody(prompt, root, onSave, onDismiss, kind)
    }
}

@Composable
fun PromptEditorBody(prompt: SavedPrompt?, root: String?, onSave: suspend (PromptDraft) -> UiText?, onDone: () -> Unit, kind: String? = null) {
    var title by remember { mutableStateOf(prompt?.title.orEmpty()) }
    var body by remember { mutableStateOf(prompt?.body.orEmpty()) }
    var scope by remember { mutableStateOf(prompt?.scope ?: SCOPE_ALL) }
    var error by remember { mutableStateOf<UiText?>(null) }
    var busy by remember { mutableStateOf(false) }
    val coroutines = rememberCoroutineScope()
    val target = scopeTarget(scope, root)
    Column(
        Modifier
            .fillMaxWidth()
            .imePadding()
            .verticalScroll(rememberScrollState())
            .padding(start = 16.dp, end = 16.dp, bottom = 12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(
            text = stringResource(if (prompt == null) (if (kind == null) R.string.prompts_add else R.string.quick_add) else R.string.prompts_edit_title),
            style = Orrery.type.title,
            modifier = Modifier.padding(start = 6.dp, top = 4.dp, bottom = 2.dp),
        )
        OrreryTextField(
            value = title,
            onValueChange = { title = it.take(MAX_PROMPT_TITLE) },
            label = stringResource(R.string.prompts_field_title),
            enabled = !busy,
            modifier = Modifier.testTag("prompt-title"),
        )
        OrreryTextField(
            value = body,
            onValueChange = { body = it.take(MAX_PROMPT_BODY) },
            label = stringResource(R.string.prompts_field_body),
            singleLine = false,
            maxLines = 8,
            enabled = !busy,
            imeAction = androidx.compose.ui.text.input.ImeAction.Default,
            modifier = Modifier.testTag("prompt-body"),
        )
        if (target != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OrreryFilterChip(
                    label = stringResource(R.string.prompts_scope_all),
                    selected = scope == SCOPE_ALL,
                    onClick = { scope = SCOPE_ALL },
                    modifier = Modifier.testTag("prompt-scope-all"),
                )
                OrreryFilterChip(
                    label = stringResource(R.string.prompts_scope_here),
                    selected = scope != SCOPE_ALL,
                    onClick = { scope = target },
                    modifier = Modifier.testTag("prompt-scope-here"),
                )
            }
        }
        error?.let {
            Text(text = it.asString(), style = Orrery.type.caption.copy(color = Orrery.colors.error), modifier = Modifier.testTag("prompt-error"))
        }
        OrreryButton(
            label = stringResource(R.string.prompts_save),
            loading = busy,
            onClick = {
                val draft = PromptDraft(prompt?.id, title, body, scope, prompt?.kind ?: kind)
                val invalid = draftError(draft)
                if (invalid != null) {
                    error = promptFailureText(PromptFailure(invalid), null)
                } else {
                    busy = true
                    error = null
                    coroutines.launch {
                        val failure = onSave(draft)
                        busy = false
                        if (failure == null) onDone() else error = failure
                    }
                }
            },
            modifier = Modifier.padding(top = 4.dp).testTag("prompt-save"),
        )
    }
}
