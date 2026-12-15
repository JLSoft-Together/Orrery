package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery
import kotlin.math.roundToInt

@Composable
fun OrrerySegmented(
    labels: List<String>,
    index: Int,
    onChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    tagPrefix: String = "seg",
) {
    val colors = Orrery.colors
    val shape = Orrery.shape
    val radius = shape.control
    val outer = remember(radius) { RoundedCornerShape(radius) }
    val inner = remember(radius) { RoundedCornerShape(radius - 2.dp) }
    val n = labels.size.coerceAtLeast(1)
    val slot by animateFloatAsState(index.toFloat(), Orrery.motion.base(), label = "slot")
    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .background(colors.raised, outer)
            .border(shape.hairline, colors.line, outer)
            .padding(3.dp),
    ) {
        val cell = maxWidth / n
        Box(
            Modifier
                .offset { IntOffset((cell.roundToPx() * slot).roundToInt(), 0) }
                .width(cell)
                .height(shape.touch - 4.dp)
                .background(colors.control, inner)
                .border(shape.hairline, colors.lineStrong, inner),
        )
        Row(Modifier.height(shape.touch - 4.dp)) {
            labels.forEachIndexed { i, label ->
                val ink by animateColorAsState(if (i == index) colors.ink else colors.inkMuted, Orrery.motion.base(), label = "ink")
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .testTag("$tagPrefix-$i")
                        .semantics { selected = i == index }
                        .clickable(role = Role.Tab, indication = null, interactionSource = remember { MutableInteractionSource() }) { onChange(i) },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(text = label, style = Orrery.type.bodyStrong.copy(color = ink), maxLines = 1)
                }
            }
        }
    }
}
