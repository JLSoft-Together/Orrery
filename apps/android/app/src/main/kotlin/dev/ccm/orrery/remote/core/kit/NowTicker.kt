package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.runtime.rememberUpdatedState
import kotlinx.coroutines.delay

private const val TICK_MILLIS = 1_000L

@Composable
fun rememberNowMillis(active: Boolean, clock: () -> Long = System::currentTimeMillis): State<Long> {
    val source = rememberUpdatedState(clock)
    return produceState(initialValue = clock(), active) {
        value = source.value()
        while (active) {
            delay(TICK_MILLIS)
            value = source.value()
        }
    }
}
