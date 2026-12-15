package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.OutboxItem
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState

@Composable
fun OutboxBubble(item: OutboxItem, onResend: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val unsent = item.state == OutboxState.Unsent
    val sending = item.state == OutboxState.Sending
    val maxWidth = (LocalConfiguration.current.screenWidthDp * 0.82f).dp
    val shape = RoundedCornerShape(22.dp)
    Column(modifier.fillMaxWidth().testTag("chat-out-${item.id}"), horizontalAlignment = Alignment.End) {
        Box(
            Modifier
                .widthIn(max = maxWidth)
                .then(if (unsent) Modifier.border(Orrery.shape.hairline, colors.lineStrong, shape) else Modifier.background(colors.raised, shape))
                .padding(horizontal = 16.dp, vertical = 10.dp),
        ) {
            Text(
                text = item.text,
                style = chatBodyStyle().copy(fontSize = 16.sp, lineHeight = 24.sp, color = if (unsent || sending) colors.inkMuted else colors.ink),
            )
        }
        if (unsent) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.End) {
                Icon(Icons.Outlined.ErrorOutline, contentDescription = null, modifier = Modifier.size(15.dp), tint = colors.waiting)
                Spacer(Modifier.width(6.dp))
                Text(text = stringResource(R.string.chat_unsent), style = Orrery.type.caption.copy(color = colors.waiting))
                OrreryButton(
                    label = stringResource(R.string.chat_resend),
                    onClick = onResend,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("chat-resend-${item.id}"),
                )
            }
        }
    }
}
