package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Build
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ChatTool
import dev.ccm.orrery.remote.feature.chat.domain.ChatTools

@Composable
fun MeBubble(text: String, modifier: Modifier = Modifier, muted: Boolean = false) {
    val colors = Orrery.colors
    val maxWidth = (LocalConfiguration.current.screenWidthDp * 0.82f).dp
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
        Box(
            Modifier
                .widthIn(max = maxWidth)
                .background(colors.raised, RoundedCornerShape(22.dp))
                .padding(horizontal = 16.dp, vertical = 10.dp),
        ) {
            Text(text = text, style = chatBodyStyle().copy(fontSize = 16.sp, lineHeight = 24.sp, color = if (muted) colors.inkMuted else colors.ink))
        }
    }
}

@Composable
fun AiText(
    entry: ChatEntry.Ai,
    modifier: Modifier = Modifier,
    onTerminal: (() -> Unit)? = null,
    onCopyCode: ((String) -> Unit)? = null,
) {
    Column(modifier.fillMaxWidth()) {
        ChatMarkdown(entry.blocks, copyLabel = stringResource(R.string.chat_copy), onCopyCode = onCopyCode)
        if (entry.item.cut && onTerminal != null) {
            OrreryButton(
                label = stringResource(R.string.chat_cut_more),
                onClick = onTerminal,
                icon = Icons.Rounded.Terminal,
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("chat-cut"),
            )
        }
    }
}

@Composable
fun ToolsLine(item: ChatTools, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    var open by rememberSaveable(item.id) { mutableStateOf(false) }
    val turn by animateFloatAsState(if (open) 90f else 0f, Orrery.motion.fast(), label = "chevron")
    val resources = LocalContext.current.resources
    val errors = item.items.any { it.err }
    val summary = remember(item.sum) { resources.toolSummary(item.sum) }
    Column(modifier.fillMaxWidth()) {
        Row(
            Modifier
                .clickable(role = Role.Button) { open = !open }
                .defaultMinSize(minHeight = 44.dp)
                .testTag("chat-tools-${item.id}"),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                if (errors) Icons.Outlined.ErrorOutline else Icons.Outlined.Build,
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = if (errors) colors.error else colors.inkMuted,
            )
            Spacer(Modifier.padding(start = 8.dp))
            Text(text = summary, style = Orrery.type.body, modifier = Modifier.weight(1f, fill = false))
            Icon(Icons.Rounded.ChevronRight, contentDescription = null, modifier = Modifier.padding(start = 4.dp, end = 8.dp).size(18.dp).rotate(turn), tint = colors.inkMuted)
        }
        if (open) {
            val line = colors.lineStrong
            Column(
                Modifier
                    .padding(start = 7.dp, bottom = 4.dp)
                    .drawBehind { drawLine(line, Offset(0f, 0f), Offset(0f, size.height), strokeWidth = 1.5.dp.toPx()) }
                    .padding(start = 16.dp, top = 2.dp, bottom = 2.dp),
            ) {
                for (tool in item.items) ToolRow(tool)
                if (item.more > 0) {
                    Text(text = stringResource(R.string.chat_more, item.more), style = Orrery.type.caption, modifier = Modifier.padding(vertical = 3.dp))
                }
            }
        }
    }
}

@Composable
private fun ToolRow(tool: ChatTool) {
    val colors = Orrery.colors
    val resources = LocalContext.current.resources
    val base = Orrery.type.body.copy(fontSize = 13.5.sp, color = if (tool.err) colors.error else colors.inkMuted)
    val mono = Orrery.type.mono
    val text = remember(tool, colors, mono) {
        buildAnnotatedString {
            append(resources.toolVerb(tool.cat, tool.tool))
            val target = tool.target
            if (!target.isNullOrEmpty()) {
                append(" ")
                withStyle(SpanStyle(fontFamily = mono.fontFamily, fontSize = 12.5.sp, color = if (tool.err) colors.error else colors.ink)) { append(target) }
            }
        }
    }
    Text(text = text, style = base, modifier = Modifier.padding(vertical = 3.dp), overflow = TextOverflow.Ellipsis)
}
