package dev.ccm.orrery.remote.feature.clip.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentPasteGo
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun ClipTileContent(onClick: () -> Unit, modifier: Modifier = Modifier) {
    OrreryCard(modifier = modifier.testTag("clip-send"), onClick = onClick) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Outlined.ContentPasteGo, contentDescription = null, tint = Orrery.colors.accentInk, modifier = Modifier.size(20.dp))
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Text(text = stringResource(R.string.clip_send_title), style = Orrery.type.titleSmall)
                Text(text = stringResource(R.string.clip_send_hint), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
            }
        }
    }
}

@Composable
fun ClipTile(vm: ClipViewModel, onToast: (UiText) -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val toast by rememberUpdatedState(onToast)
    LaunchedEffect(vm) { vm.runner.toasts.collect { toast(it.text) } }
    if (!ui.available) return
    ClipTileContent(onClick = vm::send, modifier = modifier)
}

@Composable
fun ClipListener(vm: ClipViewModel, onToast: (UiText) -> Unit) {
    val toast by rememberUpdatedState(onToast)
    LaunchedEffect(vm) { vm.runner.toasts.collect { toast(it.text) } }
    LaunchedEffect(vm) { vm.listen() }
}
