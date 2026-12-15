package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.viewers.domain.git.Age
import dev.ccm.orrery.remote.feature.viewers.domain.git.ageOf

@Composable
fun ageText(seconds: Long): String {
    val now = remember { System.currentTimeMillis() / MILLIS }
    return when (val age = ageOf(now, seconds)) {
        Age.Now -> stringResource(R.string.duration_less_than_minute)
        is Age.Minutes -> stringResource(R.string.duration_minutes, age.n)
        is Age.Hours -> stringResource(R.string.duration_hours, age.n)
        is Age.Days -> stringResource(R.string.duration_days, age.n)
        is Age.Date -> age.iso
    }
}

private const val MILLIS = 1000L
