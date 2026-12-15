package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.core.theme.Orrery
import kotlinx.coroutines.delay

@Immutable
sealed interface UiState<out T> {
    data object Loading : UiState<Nothing>

    data class Content<T>(val value: T) : UiState<T>

    data class Empty(val title: String, val body: String? = null) : UiState<Nothing>

    data class Error(val message: String) : UiState<Nothing>
}

@Composable
fun <T> StateHost(
    state: UiState<T>,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    loading: @Composable () -> Unit = { LoadingState() },
    emptyActions: @Composable ColumnScope.() -> Unit = {},
    content: @Composable (T) -> Unit,
) {
    val motion = Orrery.motion
    AnimatedContent(
        targetState = state,
        modifier = modifier,
        contentKey = { it::class },
        transitionSpec = { fadeIn(motion.base()) togetherWith fadeOut(motion.fast()) },
        label = "state",
    ) { current ->
        when (current) {
            UiState.Loading -> loading()
            is UiState.Content -> content(current.value)
            is UiState.Empty -> EmptyState(title = current.title, body = current.body, actions = emptyActions)
            is UiState.Error -> ErrorState(onRetry = onRetry, body = current.message)
        }
    }
}

@Composable
fun ErrorRetry(
    message: String,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    retryLabel: String = stringResource(R.string.retry),
) {
    Row(
        modifier = modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = message, style = Orrery.type.body.copy(color = Orrery.colors.error), modifier = Modifier.weight(1f))
        OrreryButton(label = retryLabel, onClick = onRetry, kind = ButtonKind.Ghost, expand = false)
    }
}

@Composable
fun rememberCountdown(targetMillis: Long?, nowMillis: () -> Long = System::currentTimeMillis): State<Int?> {
    val clock = rememberUpdatedState(nowMillis)
    return produceState<Int?>(initialValue = targetMillis?.let { countdownSeconds(it, clock.value()) }, targetMillis) {
        val target = targetMillis
        if (target == null) {
            value = null
            return@produceState
        }
        while (true) {
            val left = target - clock.value()
            value = countdownSeconds(target, clock.value())
            if (left <= 0L) break
            delay(left % 1000L + 1L)
        }
    }
}

fun countdownSeconds(targetMillis: Long, nowMillis: Long): Int {
    val left = targetMillis - nowMillis
    return if (left <= 0L) 0 else ((left + 999L) / 1000L).toInt()
}
