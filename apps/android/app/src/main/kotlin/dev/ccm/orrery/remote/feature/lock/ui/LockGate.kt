package dev.ccm.orrery.remote.feature.lock.ui

import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.compose.currentStateAsState
import dev.ccm.orrery.remote.feature.lock.data.PrivacyWindow
import dev.ccm.orrery.remote.feature.lock.domain.AppLock
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.launch

@Composable
fun LockGate(lock: AppLock, content: @Composable () -> Unit) {
    val state by lock.state.collectAsStateWithLifecycle()
    val activity = LocalActivity.current
    DisposableEffect(activity, state.enabled) {
        activity?.let { PrivacyWindow.setSecure(it, state.enabled) }
        onDispose { }
    }
    val lifecycle by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
    val resumed = lifecycle.isAtLeast(Lifecycle.State.STARTED)
    val shut = state.shut
    val cover = state.enabled && !resumed && !shut
    val focus = LocalFocusManager.current
    LaunchedEffect(shut) { if (shut) focus.clearFocus(force = true) }
    Box(Modifier.fillMaxSize()) {
        val hidden = shut || cover
        Box(
            Modifier
                .fillMaxSize()
                .alpha(if (hidden) 0f else 1f)
                .then(if (hidden) Modifier.clearAndSetSemantics { } else Modifier),
        ) { content() }
        if (shut) {
            LockPane(lock)
        } else if (cover) {
            LockCover()
        }
    }
}

@Composable
private fun LockPane(lock: AppLock) {
    val state by lock.state.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    var confirming by remember { mutableStateOf(false) }
    var shakes by remember { mutableIntStateOf(0) }
    var wasBusy by remember { mutableStateOf(false) }
    LaunchedEffect(state.busy) {
        val ended = wasBusy && !state.busy
        wasBusy = state.busy
        if (ended && state.last == AuthOutcome.Failed) shakes++
    }
    LaunchedEffect(state.loaded) {
        if (state.loaded && !state.busy) lock.unlock()
    }
    val actions = remember(lock) {
        LockScreenActions(
            onUnlock = { scope.launch { lock.unlock() } },
            onOpenSecurity = { PrivacyWindow.openSecuritySettings(context) },
            onAskTurnOff = {
                scope.launch {
                    if (lock.isDeviceInsecure()) confirming = true else lock.unlock()
                }
            },
            onTurnOff = {
                scope.launch {
                    val done = lock.turnOffWithoutAuth()
                    confirming = false
                    if (!done) lock.unlock()
                }
            },
            onCancelTurnOff = { confirming = false },
        )
    }
    LockScreen(LockScreenState(state.busy, state.last, confirming, shakes), actions)
}
