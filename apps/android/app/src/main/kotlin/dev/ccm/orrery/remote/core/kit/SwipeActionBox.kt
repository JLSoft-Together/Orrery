package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

class SwipeAction(val label: String, val icon: ImageVector, val tint: Color, val onTrigger: () -> Unit)

@Composable
fun SwipeActionBox(
    modifier: Modifier = Modifier,
    start: SwipeAction? = null,
    end: SwipeAction? = null,
    content: @Composable () -> Unit,
) {
    val currentStart = rememberUpdatedState(start)
    val currentEnd = rememberUpdatedState(end)
    val fired = remember { booleanArrayOf(false) }
    val state = rememberSwipeToDismissBoxState(
        confirmValueChange = { value ->
            if (!fired[0]) {
                when (value) {
                    SwipeToDismissBoxValue.StartToEnd -> currentStart.value?.let { fired[0] = true; it.onTrigger() }
                    SwipeToDismissBoxValue.EndToStart -> currentEnd.value?.let { fired[0] = true; it.onTrigger() }
                    SwipeToDismissBoxValue.Settled -> Unit
                }
            }
            false
        },
    )
    LaunchedEffect(state.dismissDirection) {
        if (state.dismissDirection == SwipeToDismissBoxValue.Settled) fired[0] = false
    }
    SwipeToDismissBox(
        state = state,
        modifier = modifier,
        enableDismissFromStartToEnd = start != null,
        enableDismissFromEndToStart = end != null,
        backgroundContent = {
            val action = when (state.dismissDirection) {
                SwipeToDismissBoxValue.StartToEnd -> start
                SwipeToDismissBoxValue.EndToStart -> end
                SwipeToDismissBoxValue.Settled -> null
            }
            if (action != null) SwipeBack(action, atStart = state.dismissDirection == SwipeToDismissBoxValue.StartToEnd)
        },
        content = { content() },
    )
}

@Composable
private fun SwipeBack(action: SwipeAction, atStart: Boolean) {
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    Row(
        modifier = Modifier.fillMaxSize().background(action.tint.copy(alpha = 0.14f), form).padding(horizontal = 24.dp),
        horizontalArrangement = if (atStart) Arrangement.Start else Arrangement.End,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(action.icon, contentDescription = null, tint = action.tint)
        Spacer(Modifier.width(8.dp))
        Text(text = action.label, style = Orrery.type.button.copy(color = action.tint))
    }
}
