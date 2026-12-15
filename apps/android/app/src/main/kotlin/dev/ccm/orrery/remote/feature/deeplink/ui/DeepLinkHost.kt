package dev.ccm.orrery.remote.feature.deeplink.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost
import dev.ccm.orrery.remote.feature.actions.api.StopPromptHost
import dev.ccm.orrery.remote.feature.deeplink.api.DeepLinkInbox
import dev.ccm.orrery.remote.feature.deeplink.api.LinkSurface
import dev.ccm.orrery.remote.feature.deeplink.engine.DeepLinkRunner
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

private class RunSlot {
    var job: Job? = null
}

@Composable
fun DeepLinkHost(inbox: DeepLinkInbox, surface: LinkSurface, runner: DeepLinkRunner, shut: Boolean) {
    val pending by inbox.pending.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    val slot = remember { RunSlot() }
    LaunchedEffect(pending, shut) {
        val item = pending ?: return@LaunchedEffect
        if (shut) return@LaunchedEffect
        inbox.consume(item)
        slot.job?.cancel()
        slot.job = scope.launch { runner.run(item.link) }
    }
    val snackbars = remember { SnackbarHostState() }
    ToastEffect(surface.toasts, snackbars)
    val active by surface.active.collectAsStateWithLifecycle()
    Box(Modifier.fillMaxSize()) {
        active?.let {
            StopPromptHost(it.stopper)
            MenuUndoHost(it.answerer, Modifier.align(Alignment.BottomCenter))
        }
        OrreryToastHost(snackbars, Modifier.align(Alignment.BottomCenter))
    }
}
