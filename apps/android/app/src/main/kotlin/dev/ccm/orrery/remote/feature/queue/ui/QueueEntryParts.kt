package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Box
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.QuestionAnswer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.CountBadge
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryPill
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun QueueOpenButton(count: Int, onOpen: () -> Unit, modifier: Modifier = Modifier) {
    if (count <= 0) return
    Box(modifier.testTag("queue-open")) {
        OrreryIconButton(
            icon = Icons.Rounded.QuestionAnswer,
            contentDescription = stringResource(R.string.queue_open, count),
            onClick = onOpen,
            tint = Orrery.colors.waiting,
        )
        CountBadge(count, Modifier.align(Alignment.TopEnd))
    }
}

@Composable
fun QueueNudgePill(others: Int, visible: Boolean, onOpen: () -> Unit, modifier: Modifier = Modifier) {
    var hidden by rememberSaveable { mutableStateOf(false) }
    AnimatedVisibility(
        visible = visible && !hidden,
        modifier = modifier,
        enter = fadeIn(Orrery.motion.fast()),
        exit = fadeOut(Orrery.motion.fast()),
    ) {
        OrreryPill(
            label = stringResource(R.string.queue_more, others),
            onClick = onOpen,
            onHide = { hidden = true },
            hideDescription = stringResource(R.string.queue_hide),
            modifier = Modifier.testTag("queue-nudge"),
        )
    }
}
