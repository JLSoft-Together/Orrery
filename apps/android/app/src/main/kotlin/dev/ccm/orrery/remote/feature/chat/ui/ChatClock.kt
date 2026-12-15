package dev.ccm.orrery.remote.feature.chat.ui

import android.content.res.Resources
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.chat.domain.ElapsedUnit
import dev.ccm.orrery.remote.feature.chat.domain.msToNextMinute
import dev.ccm.orrery.remote.feature.chat.domain.shortElapsed
import kotlinx.coroutines.delay

@Composable
fun rememberMinuteNow(clock: () -> Long = System::currentTimeMillis): State<Long> {
    val source = rememberUpdatedState(clock)
    return produceState(initialValue = clock()) {
        while (true) {
            delay(msToNextMinute(source.value()))
            value = source.value()
        }
    }
}

fun Resources.elapsedText(millis: Long): String {
    val e = shortElapsed(millis)
    return when (e.unit) {
        ElapsedUnit.LessThanMinute -> getString(R.string.duration_less_than_minute)
        ElapsedUnit.Minutes -> getString(R.string.duration_minutes, e.value)
        ElapsedUnit.Hours -> getString(R.string.duration_hours, e.value)
        ElapsedUnit.Days -> getString(R.string.duration_days, e.value)
    }
}

@Composable
fun elapsedLabel(millis: Long): String = LocalContext.current.resources.elapsedText(millis)
