package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ChromeReaderMode
import androidx.compose.material.icons.rounded.LinkOff
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo

@Composable
fun waitLabel(text: String?): String = when (text) {
    "permission" -> stringResource(R.string.inbox_reason_permission)
    "question" -> stringResource(R.string.inbox_reason_question)
    null, "other" -> stringResource(R.string.chip_waiting)
    else -> text
}

@Composable
fun PermissionBar(pane: TerminalPaneInfo, enabled: Boolean, onKeys: (String) -> Unit, modifier: Modifier = Modifier) {
    val c = Orrery.colors
    val haptics = LocalHapticFeedback.current
    Box(modifier.fillMaxWidth().quietSize()) {
        if (!pane.isAsked) return@Box
        val form = RoundedCornerShape(Orrery.shape.card)
        Column(
            Modifier
                .fillMaxWidth()
                .padding(start = 12.dp, top = 8.dp, end = 12.dp, bottom = 4.dp)
                .clip(form)
                .background(c.waiting.copy(alpha = 0.1f))
                .border(1.dp, c.waiting.copy(alpha = 0.38f), form)
                .padding(12.dp)
                .testTag("permission-bar"),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(Icons.Rounded.Schedule, contentDescription = null, modifier = Modifier.size(18.dp), tint = c.waiting)
                Spacer(Modifier.width(8.dp))
                Text(
                    waitLabel(pane.waitText),
                    modifier = Modifier.weight(1f),
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    style = Orrery.type.body.copy(fontWeight = FontWeight.SemiBold, color = c.ink),
                )
            }
            Spacer(Modifier.height(10.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                for ((label, keys, kind) in ANSWERS) {
                    OrreryButton(
                        label = stringResource(label),
                        kind = kind,
                        expand = false,
                        modifier = Modifier.testTag("answer-$keys"),
                        onClick = if (enabled) ({
                            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                            onKeys(keys)
                        }) else null,
                    )
                }
            }
        }
    }
}

private val ANSWERS = listOf(
    Triple(R.string.answer_yes, "approve", ButtonKind.Primary),
    Triple(R.string.answer_yes_always, "2", ButtonKind.Secondary),
    Triple(R.string.answer_no, "deny", ButtonKind.Secondary),
    Triple(R.string.answer_esc, "esc", ButtonKind.Secondary),
)

@Composable
fun UnsentStrip(queued: Int, onSend: (() -> Unit)?, onDrop: (() -> Unit)?, modifier: Modifier = Modifier) {
    val c = Orrery.colors
    Row(
        modifier
            .fillMaxWidth()
            .background(c.waiting.copy(alpha = 0.12f))
            .padding(start = 12.dp, end = 4.dp)
            .testTag("term-unsent"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.LinkOff, contentDescription = null, modifier = Modifier.size(16.dp), tint = c.waiting)
        Spacer(Modifier.width(8.dp))
        Text(
            pluralStringResource(R.plurals.term_unsent, queued, queued),
            modifier = Modifier.weight(1f),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = Orrery.type.body.copy(fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = c.waiting),
        )
        StripButton(stringResource(R.string.term_send_unsent), onSend, Modifier.testTag("term-unsent-send"))
        StripButton(stringResource(R.string.term_drop_unsent), onDrop, Modifier.testTag("term-unsent-drop"))
    }
}

@Composable
private fun StripButton(label: String, onClick: (() -> Unit)?, modifier: Modifier) {
    val c = Orrery.colors
    Box(
        modifier
            .defaultMinSize(minWidth = 48.dp, minHeight = 40.dp)
            .clip(RoundedCornerShape(Orrery.shape.control))
            .clickable(enabled = onClick != null, role = Role.Button) { onClick?.invoke() }
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, style = Orrery.type.button.copy(fontWeight = FontWeight.Bold, color = if (onClick != null) c.ink else c.inkFaint))
    }
}

@Composable
fun ReadButton(onClick: () -> Unit, modifier: Modifier = Modifier) {
    val c = Orrery.colors
    val hint = stringResource(R.string.read_open_hint)
    val form = remember { RoundedCornerShape(8.dp) }
    Row(
        modifier
            .testTag("read-open")
            .defaultMinSize(minWidth = 44.dp, minHeight = 44.dp)
            .clip(form)
            .background(c.surface.copy(alpha = 0.92f))
            .border(1.dp, c.lineStrong, form)
            .clickable(indication = ripple(), interactionSource = null, onClick = onClick)
            .clearAndSetSemantics {
                contentDescription = hint
                role = Role.Button
            }
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.AutoMirrored.Outlined.ChromeReaderMode, contentDescription = null, modifier = Modifier.size(18.dp), tint = c.ink)
        Spacer(Modifier.width(6.dp))
        Text(stringResource(R.string.read_open), style = Orrery.type.body.copy(fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = c.ink))
    }
}
