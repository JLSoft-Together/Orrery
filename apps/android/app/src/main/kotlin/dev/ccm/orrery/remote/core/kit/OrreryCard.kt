package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryCard(
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null,
    onLongClick: (() -> Unit)? = null,
    barColor: Color? = null,
    padding: PaddingValues = PaddingValues(14.dp),
    muted: Boolean = false,
    content: @Composable () -> Unit,
) {
    val colors = Orrery.colors
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    val interactive = onClick != null || onLongClick != null
    val source = remember { MutableInteractionSource() }
    val base = if (interactive) modifier.pressScale(source, 0.98f) else modifier
    Box(
        modifier = base
            .background(if (muted) colors.raised else colors.surface, form)
            .border(Orrery.shape.hairline, colors.line, form)
            .clip(form)
            .then(
                if (interactive) {
                    Modifier.combinedClickable(
                        interactionSource = source,
                        indication = ripple(),
                        onClick = { onClick?.invoke() },
                        onLongClick = onLongClick,
                    )
                } else {
                    Modifier
                },
            )
    ) {
        Box(Modifier.padding(padding)) { content() }
        if (barColor != null) {
            Box(Modifier.align(Alignment.CenterStart).fillMaxHeight().width(3.dp).background(barColor))
        }
    }
}

@Composable
fun SectionLabel(text: String, modifier: Modifier = Modifier, count: Int? = null) {
    val label = if (count == null) text else "$text, $count"
    Text(
        text = label.uppercase(),
        style = Orrery.type.section,
        modifier = modifier.padding(start = 4.dp, top = 16.dp, end = 4.dp, bottom = 8.dp),
    )
}
