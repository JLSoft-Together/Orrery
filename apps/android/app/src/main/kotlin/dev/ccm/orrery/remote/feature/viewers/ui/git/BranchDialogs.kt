package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialog
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.git.PUSH_PREVIEW_ROWS

@Composable
fun BranchDialogsHost(dialogs: BranchDialogs, head: String?, vm: BranchesViewModel) {
    if (dialogs.creating) NewBranchDialog(head, onCreate = vm::create, onDismiss = vm::dismissCreate)
    dialogs.push?.let { PushDialog(it, onConfirm = vm::confirmPush, onDismiss = vm::cancelPush) }
    dialogs.delete?.let { ref ->
        ConfirmDialog(
            title = stringResource(R.string.v_delete_branch_title, ref.name),
            body = stringResource(R.string.v_delete_branch_body),
            confirmLabel = stringResource(R.string.v_delete_branch),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = vm::confirmDelete,
            onDismiss = vm::cancelDelete,
            danger = true,
        )
    }
}

@Composable
private fun NewBranchDialog(head: String?, onCreate: (String) -> Unit, onDismiss: () -> Unit) {
    var name by remember { mutableStateOf("") }
    OrreryDialog(
        onDismiss = onDismiss,
        title = stringResource(R.string.v_new_branch),
        body = head?.let { stringResource(R.string.v_branch_from, it) },
        content = {
            OrreryTextField(
                value = name,
                onValueChange = { name = it },
                placeholder = stringResource(R.string.v_branch_name),
                onImeAction = { onCreate(name) },
                modifier = Modifier.testTag("new-branch-name"),
            )
        },
    ) {
        OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false)
        OrreryButton(
            label = stringResource(R.string.v_create),
            onClick = if (name.isBlank()) null else ({ onCreate(name) }),
            expand = false,
            modifier = Modifier.testTag("new-branch-go"),
        )
    }
}

@Composable
private fun PushDialog(request: PushRequest, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    val preview = request.preview
    OrreryDialog(
        onDismiss = onDismiss,
        title = stringResource(R.string.v_push_title, preview.local),
        content = {
            Column {
                Text(
                    stringResource(R.string.v_push_target, preview.target),
                    style = Orrery.type.titleSmall.copy(fontWeight = FontWeight.Bold),
                    modifier = Modifier.testTag("push-target"),
                )
                Text(
                    text = if (preview.exists) pluralStringResource(R.plurals.v_push_outgoing, preview.commits.size, preview.commits.size) else stringResource(R.string.v_push_new_branch),
                    style = Orrery.type.body,
                    modifier = Modifier.padding(top = 4.dp),
                )
                for (commit in preview.commits.take(PUSH_PREVIEW_ROWS)) {
                    Text(
                        "${commit.shortHash}  ${commit.subject}",
                        style = Orrery.type.caption,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                }
                if (preview.commits.size > PUSH_PREVIEW_ROWS || preview.more) {
                    Text(stringResource(R.string.v_and_more), style = Orrery.type.caption, modifier = Modifier.padding(top = 4.dp))
                }
                Text(
                    stringResource(R.string.v_push_confirm_note),
                    style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                    modifier = Modifier.padding(top = 12.dp),
                )
            }
        },
    ) {
        OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("push-cancel"))
        OrreryButton(label = stringResource(R.string.v_push_action), onClick = onConfirm, kind = ButtonKind.Danger, expand = false, modifier = Modifier.testTag("push-go"))
    }
}
