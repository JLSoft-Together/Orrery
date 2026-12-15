package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.KeyboardArrowUp
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind

@Composable
fun ExtraKeysSheet(
    kind: PaneKeyKind,
    keys: List<ExtraKey>,
    onChange: (List<ExtraKey>) -> Unit,
    onReset: () -> Unit,
    onDismiss: () -> Unit,
) {
    OrreryBottomSheet(onDismiss) { ExtraKeysSheetBody(kind, keys, onChange, onReset) }
}

@Composable
fun ExtraKeysSheetBody(kind: PaneKeyKind, keys: List<ExtraKey>, onChange: (List<ExtraKey>) -> Unit, onReset: () -> Unit) {
    run {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 12.dp).testTag("keys-sheet"), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.keys_title), style = Orrery.type.title)
            Text(
                stringResource(if (kind == PaneKeyKind.Agent) R.string.keys_for_agent else R.string.keys_for_shell),
                style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
            )
            Text(stringResource(R.string.keys_in_use), style = Orrery.type.titleSmall, modifier = Modifier.padding(top = 4.dp))
            for ((index, key) in keys.withIndex()) {
                ListRow(
                    title = labelOf(key),
                    trailing = {
                        Row {
                            OrreryIconButton(
                                icon = Icons.Rounded.KeyboardArrowUp,
                                contentDescription = stringResource(R.string.keys_move_up),
                                onClick = { onChange(ExtraKeysConfig.move(keys, key, -1)) },
                                enabled = index > 0,
                                modifier = Modifier.testTag("keys-up-${key.id}"),
                            )
                            OrreryIconButton(
                                icon = Icons.Rounded.KeyboardArrowDown,
                                contentDescription = stringResource(R.string.keys_move_down),
                                onClick = { onChange(ExtraKeysConfig.move(keys, key, 1)) },
                                enabled = index < keys.lastIndex,
                                modifier = Modifier.testTag("keys-down-${key.id}"),
                            )
                            OrreryIconButton(
                                icon = Icons.Rounded.Close,
                                contentDescription = stringResource(R.string.keys_remove),
                                onClick = { onChange(ExtraKeysConfig.toggle(keys, key)) },
                                enabled = keys.size > 1,
                                modifier = Modifier.testTag("keys-remove-${key.id}"),
                            )
                        }
                    },
                    modifier = Modifier.testTag("keys-row-${key.id}"),
                )
            }
            val rest = ExtraKeysConfig.available(keys)
            if (rest.isNotEmpty()) {
                Text(stringResource(R.string.keys_available), style = Orrery.type.titleSmall, modifier = Modifier.padding(top = 8.dp))
                for (key in rest) {
                    ListRow(
                        title = labelOf(key),
                        trailing = {
                            OrreryIconButton(
                                icon = Icons.Rounded.Add,
                                contentDescription = stringResource(R.string.keys_add),
                                onClick = { onChange(ExtraKeysConfig.toggle(keys, key)) },
                                modifier = Modifier.testTag("keys-add-${key.id}"),
                            )
                        },
                        modifier = Modifier.testTag("keys-avail-${key.id}"),
                    )
                }
            }
            OrreryButton(
                label = stringResource(R.string.keys_reset),
                onClick = onReset,
                kind = ButtonKind.Secondary,
                modifier = Modifier.padding(top = 8.dp).testTag("keys-reset"),
            )
        }
    }
}

private fun labelOf(key: ExtraKey): String = key.label ?: key.id
