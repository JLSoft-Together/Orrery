package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.automirrored.rounded.KeyboardReturn
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.outlined.Keyboard
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.KeyCap
import dev.ccm.orrery.remote.core.kit.KeyCapState
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.kit.pressScale
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun InputBar(
    enabled: Boolean,
    direct: Boolean,
    onToggleDirect: () -> Unit,
    onFocusChange: (Boolean) -> Unit,
    onSubmit: (String) -> Boolean,
    modifier: Modifier = Modifier,
    clearTick: Int = 0,
    hint: InputHint = if (enabled) InputHint.Ready else InputHint.Offline,
) {
    val c = Orrery.colors
    val haptics = LocalHapticFeedback.current
    var text by remember { mutableStateOf("") }
    LaunchedEffect(clearTick) { if (clearTick > 0) text = "" }
    val ready = enabled && text.isNotBlank()
    val send = {
        val value = text
        if (ready && onSubmit(value)) {
            haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
            if (text == value) text = ""
        }
    }
    Row(modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, bottom = 10.dp), verticalAlignment = Alignment.Bottom) {
        OrreryIconButton(
            icon = if (direct) Icons.Rounded.Keyboard else Icons.Outlined.Keyboard,
            contentDescription = stringResource(R.string.type_direct),
            onClick = onToggleDirect,
            enabled = enabled,
            tint = if (direct) c.accentInk else c.ink,
            modifier = Modifier.testTag("direct-toggle").semantics { selected = direct },
        )
        OrreryTextField(
            value = text,
            onValueChange = { text = it },
            modifier = Modifier.weight(1f).testTag("input").onFocusChanged { onFocusChange(it.isFocused) },
            placeholder = stringResource(
                when (hint) {
                    InputHint.Ready -> R.string.input_hint
                    InputHint.ViewOnly -> R.string.role_view_only
                    InputHint.NeedFull -> R.string.role_need_full
                    InputHint.Offline -> R.string.input_offline
                },
            ),
            singleLine = false,
            maxLines = 4,
            enabled = enabled,
            imeAction = ImeAction.Default,
        )
        Spacer(Modifier.width(8.dp))
        SendButton(ready, send)
    }
}

@Composable
private fun SendButton(ready: Boolean, onClick: () -> Unit) {
    val c = Orrery.colors
    val label = stringResource(R.string.send)
    val source = remember { androidx.compose.foundation.interaction.MutableInteractionSource() }
    Box(
        Modifier
            .padding(bottom = 4.dp)
            .size(48.dp)
            .pressScale(source, 0.92f, ready)
            .clip(CircleShape)
            .background(if (ready) c.accent else c.accent.copy(alpha = 0.4f))
            .clickable(interactionSource = source, indication = null, enabled = ready, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label }
            .testTag("send"),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            Icons.AutoMirrored.Rounded.Send,
            contentDescription = null,
            modifier = Modifier.size(20.dp).alpha(if (ready) 1f else 0.8f),
            tint = c.onAccent,
        )
    }
}
