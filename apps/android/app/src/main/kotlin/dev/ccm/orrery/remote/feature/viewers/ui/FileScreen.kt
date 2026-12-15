package dev.ccm.orrery.remote.feature.viewers.ui

import android.content.ClipData
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.automirrored.outlined.InsertDriveFile
import androidx.compose.material.icons.outlined.Save
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.kit.SkeletonLines
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.FileKind
import dev.ccm.orrery.remote.feature.viewers.domain.FileView
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.domain.baseName
import dev.ccm.orrery.remote.feature.viewers.domain.sizeText
import kotlinx.coroutines.launch

@Composable
fun FileScreen(vm: FileViewModel, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val copied = UiText.Res(R.string.v_copied)
    var askLeave by remember { mutableStateOf(false) }
    ToastEffect(vm.toasts, snack)
    val leave = { if (vm.dirty) askLeave = true else onBack() }
    BackHandler(enabled = vm.dirty) { askLeave = true }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = baseName(vm.path),
                onBack = leave,
                backDescription = stringResource(R.string.back),
                actions = { FileActions(ui, vm) },
            )
            FileBody(
                ui = ui,
                vm = vm,
                onCopyMine = {
                    scope.launch {
                        clipboard.setClipEntry(ClipEntry(ClipData.newPlainText("file", vm.editText)))
                        vm.toast(copied)
                    }
                },
            )
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
    if (askLeave) {
        ConfirmDialog(
            title = stringResource(R.string.v_discard_edits_title),
            body = stringResource(R.string.v_discard_edits_body),
            confirmLabel = stringResource(R.string.v_discard),
            cancelLabel = stringResource(R.string.v_keep_editing),
            onConfirm = {
                askLeave = false
                vm.discard()
                onBack()
            },
            onDismiss = { askLeave = false },
        )
    }
}

@Composable
private fun FileActions(ui: FileUi, vm: FileViewModel) {
    val file = ui.file
    if (ui.editing) {
        OrreryButton(
            label = stringResource(R.string.save),
            onClick = if (ui.saving || !vm.dirty || !ui.full) null else vm::save,
            kind = ButtonKind.Ghost,
            icon = Icons.Outlined.Save,
            loading = ui.saving,
            expand = false,
            modifier = Modifier.testTag("file-save"),
        )
    } else if (file != null && file.editable) {
        OrreryIconButton(
            icon = Icons.Outlined.Edit,
            contentDescription = stringResource(if (ui.full) R.string.v_edit else R.string.role_need_full),
            onClick = vm::startEdit,
            enabled = ui.full,
            modifier = Modifier.testTag("file-edit"),
        )
    }
}

@Composable
private fun FileBody(ui: FileUi, vm: FileViewModel, onCopyMine: () -> Unit) {
    val file = ui.file
    if (file == null) {
        val error = ui.error
        if (error != null) {
            val limit = (error as? ViewerFailure)?.code == "limit"
            ErrorState(
                onRetry = vm::load,
                body = if (limit) stringResource(R.string.v_file_too_big_phone) else viewerErrorText(error).asString(),
                retryLabel = stringResource(R.string.v_retry),
                modifier = Modifier.testTag("file-error"),
            )
        } else {
            SkeletonLines(Modifier.fillMaxSize().testTag("file-skeleton"), count = 16)
        }
        return
    }
    val notice = fileNotice(file)
    if (notice != null || file.text == null) {
        EmptyState(
            title = notice.orEmpty(),
            art = { Icon(Icons.AutoMirrored.Outlined.InsertDriveFile, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.size(48.dp)) },
            modifier = Modifier.testTag("file-notice"),
        )
        return
    }
    Column(Modifier.fillMaxSize()) {
        FilePathLine(vm.path)
        if (ui.loading) {
            ShimmerHost(Modifier.fillMaxWidth().height(2.dp)) { SkeletonBlock(Modifier.fillMaxWidth(), height = 2.dp, radius = 1.dp) }
        }
        if (ui.diskChanged) FileConflictBanner(onCopyMine = onCopyMine, onReload = vm::load)
        Box(Modifier.weight(1f).fillMaxWidth()) {
            if (ui.editing) {
                FileEditor(vm.editor)
            } else {
                key(file.mtimeMs) { CodeView(ui.code, initialLine = vm.line) }
            }
        }
        val lines = if (ui.editing) vm.editText.count { it == '\n' } + 1 else ui.code.size
        FileFooter(lang = file.lang, lines = lines, editing = ui.editing, dirty = vm.dirty)
    }
}

@Composable
private fun fileNotice(file: FileView): String? = when (file.kind) {
    FileKind.Binary -> stringResource(R.string.v_file_binary)
    FileKind.Image -> stringResource(R.string.v_file_image)
    FileKind.TooLarge -> stringResource(R.string.v_file_too_large, sizeText(file.size))
    FileKind.Missing -> stringResource(R.string.v_err_missing)
    FileKind.Text -> if (file.invalidUtf8) stringResource(R.string.v_file_not_utf8) else null
    FileKind.Other -> stringResource(R.string.err_denied)
}
