package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import dev.ccm.orrery.remote.core.theme.Orrery

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun OrreryBottomSheet(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val colors = Orrery.colors
    val top = Orrery.shape.card + 4.dp
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier,
        sheetState = sheetState,
        shape = remember(top) { RoundedCornerShape(topStart = top, topEnd = top) },
        containerColor = colors.surface,
        contentColor = colors.ink,
        scrimColor = colors.scrim,
        tonalElevation = 0.dp,
        dragHandle = { BottomSheetDefaults.DragHandle(color = colors.lineStrong) },
    ) {
        Column(Modifier.navigationBarsPadding()) { content() }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun OrreryDialogContent(
    title: String,
    modifier: Modifier = Modifier,
    body: String? = null,
    content: (@Composable () -> Unit)? = null,
    actions: @Composable () -> Unit,
) {
    val colors = Orrery.colors
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    Column(
        modifier = modifier
            .widthIn(max = 420.dp)
            .fillMaxWidth()
            .background(colors.surface, form)
            .border(Orrery.shape.hairline, colors.line, form)
            .padding(20.dp),
    ) {
        Text(text = title, style = Orrery.type.title)
        if (body != null) {
            Spacer(Modifier.height(8.dp))
            Text(text = body, style = Orrery.type.body.copy(color = colors.inkMuted))
        }
        if (content != null) {
            Spacer(Modifier.height(12.dp))
            content()
        }
        Spacer(Modifier.height(16.dp))
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) { actions() }
    }
}

@Composable
fun OrreryDialog(
    onDismiss: () -> Unit,
    title: String,
    modifier: Modifier = Modifier,
    dismissible: Boolean = true,
    body: String? = null,
    content: (@Composable () -> Unit)? = null,
    actions: @Composable () -> Unit,
) {
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(
            dismissOnBackPress = dismissible,
            dismissOnClickOutside = dismissible,
            usePlatformDefaultWidth = false,
        ),
    ) {
        Box(
            Modifier
                .fillMaxWidth()
                .pointerInput(dismissible) { if (dismissible) detectTapGestures { onDismiss() } }
                .padding(horizontal = 24.dp),
            contentAlignment = Alignment.Center,
        ) {
            Box(Modifier.pointerInput(Unit) { detectTapGestures { } }) {
                OrreryDialogContent(title = title, modifier = modifier, body = body, content = content, actions = actions)
            }
        }
    }
}

@Composable
fun ConfirmDialog(
    title: String,
    body: String,
    confirmLabel: String,
    cancelLabel: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    danger: Boolean = false,
) {
    OrreryDialog(onDismiss = onDismiss, title = title, body = body) {
        OrreryButton(label = cancelLabel, onClick = onDismiss, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("orrery-dialog-cancel"))
        OrreryButton(
            label = confirmLabel,
            onClick = onConfirm,
            kind = if (danger) ButtonKind.Danger else ButtonKind.Primary,
            expand = false,
            modifier = Modifier.testTag("orrery-dialog-confirm"),
        )
    }
}
