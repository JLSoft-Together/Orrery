package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material3.Icon
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconTile
import dev.ccm.orrery.remote.core.kit.OrrerySegmented
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.theme.Orrery
import androidx.compose.foundation.layout.Box

private val Presets = listOf("claude", "codex", "shell")

@Composable
fun OpenPaneScreen(vm: OpenPaneViewModel, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    LaunchedEffect(vm) { vm.closed.collect { onClose() } }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas).testTag("open-pane")) {
        Column(Modifier.fillMaxSize().imePadding()) {
            OrreryTopBar(title = stringResource(R.string.open_pane), onBack = onClose, backDescription = stringResource(R.string.back))
            OpenPaneForm(ui, vm, Modifier.weight(1f))
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
private fun OpenPaneForm(ui: OpenPaneUi, vm: OpenPaneViewModel, modifier: Modifier) {
    val form = ui.form
    Column(
        modifier.verticalScroll(rememberScrollState()).padding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 32.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
    ) {
        SectionLabel(stringResource(R.string.pick_project))
        if (ui.choices.isEmpty()) {
            Text(stringResource(R.string.no_projects), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted), modifier = Modifier.padding(vertical = 12.dp))
        }
        for (choice in ui.choices) {
            ListRow(
                title = choice.label,
                subtitle = choice.dir,
                selected = form.dir == choice.dir,
                leading = { OrreryIconTile(if (choice.favorite) Icons.Rounded.Star else Icons.Outlined.Folder, active = form.dir == choice.dir) },
                onClick = { vm.pickDir(choice.dir) },
                modifier = Modifier.testTag("project-${choice.dir}"),
            )
        }
        SectionLabel(stringResource(R.string.pick_agent))
        OrrerySegmented(
            labels = listOf("Claude", "Codex", stringResource(R.string.shell)),
            index = Presets.indexOf(form.preset).coerceAtLeast(0),
            onChange = { vm.pickPreset(Presets[it]) },
            tagPrefix = "preset",
        )
        Column(Modifier.fillMaxWidth().quietSize()) {
            if (form.agentic) {
                SectionLabel(stringResource(R.string.prompt_optional))
                OrreryTextField(
                    value = form.prompt,
                    onValueChange = vm::setPrompt,
                    placeholder = stringResource(R.string.prompt_hint),
                    singleLine = false,
                    modifier = Modifier.testTag("prompt"),
                )
                SubmitRow(form.submit, form.canSubmitToggle, vm::setSubmit)
            }
        }
        Spacer(Modifier.height(12.dp))
        OrreryButton(
            label = stringResource(
                when {
                    !ui.role.canFull -> R.string.role_need_full
                    ui.online -> R.string.open_pane_action
                    else -> R.string.err_offline
                },
            ),
            onClick = if (ui.canOpen) vm::open else null,
            icon = Icons.Rounded.PlayArrow,
            loading = form.busy,
            modifier = Modifier.testTag("open"),
        )
    }
}

@Composable
private fun SubmitRow(checked: Boolean, enabled: Boolean, onChange: (Boolean) -> Unit) {
    val colors = Orrery.colors
    Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(stringResource(R.string.submit_now), style = Orrery.type.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(stringResource(R.string.submit_now_hint), style = Orrery.type.caption)
        }
        Switch(
            checked = checked,
            onCheckedChange = onChange,
            enabled = enabled,
            modifier = Modifier.testTag("submit"),
            colors = SwitchDefaults.colors(checkedTrackColor = colors.accent, checkedThumbColor = colors.onAccent),
        )
    }
}
