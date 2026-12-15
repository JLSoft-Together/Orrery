package dev.ccm.orrery.remote.feature.media.ui

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.MicNone
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.core.content.ContextCompat
import androidx.core.os.ConfigurationCompat
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.OrreryHoldButton
import dev.ccm.orrery.remote.feature.media.domain.Dictation
import dev.ccm.orrery.remote.feature.media.domain.dictationFailText
import dev.ccm.orrery.remote.feature.media.domain.joinDictated
import dev.ccm.orrery.remote.feature.media.domain.speechLocaleFor
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

@Composable
fun MicAction(
    dictation: Dictation,
    enabled: Boolean,
    getText: () -> String,
    setText: (String) -> Unit,
    onToast: (UiText) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val toast by rememberUpdatedState(onToast)
    val read by rememberUpdatedState(getText)
    val write by rememberUpdatedState(setText)
    var live by remember { mutableStateOf(false) }
    var rationale by remember { mutableStateOf(false) }
    var online by remember { mutableStateOf<CompletableDeferred<Boolean>?>(null) }
    val held = remember { booleanArrayOf(false) }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (!granted) toast(UiText.Res(R.string.media_mic_denied))
    }
    DisposableEffect(dictation) {
        onDispose { CoroutineScope(Dispatchers.Main.immediate).launch { dictation.cancel() } }
    }
    val start: () -> Unit = start@{
        val granted = ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
        if (!granted) {
            rationale = true
            return@start
        }
        held[0] = true
        val base = read()
        val language = ConfigurationCompat.getLocales(context.resources.configuration)[0]?.language ?: "en"
        live = true
        scope.launch {
            val fail = dictation.start(
                localeId = speechLocaleFor(language),
                askOnline = {
                    val ask = CompletableDeferred<Boolean>()
                    online = ask
                    try {
                        ask.await()
                    } finally {
                        online = null
                    }
                },
                onText = { words, _ -> write(joinDictated(base, words)) },
                onEnd = { live = false },
            )
            if (fail != null) {
                live = false
                toast(dictationFailText(fail))
                return@launch
            }
            if (!held[0]) dictation.stop()
        }
    }
    val end: () -> Unit = {
        held[0] = false
        scope.launch {
            dictation.stop()
            live = false
        }
    }
    OrreryHoldButton(
        icon = if (live) Icons.Rounded.Mic else Icons.Outlined.MicNone,
        contentDescription = stringResource(if (live) R.string.media_mic_listening else R.string.media_mic_hold),
        active = live,
        enabled = enabled,
        onTap = { toast(UiText.Res(R.string.media_mic_hint)) },
        onHoldStart = start,
        onHoldEnd = end,
        modifier = modifier.testTag("chat-mic"),
    )
    online?.let { ask ->
        ConfirmDialog(
            title = stringResource(R.string.media_online_title),
            body = stringResource(R.string.media_online_body),
            confirmLabel = stringResource(R.string.media_online_allow),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = { ask.complete(true) },
            onDismiss = { ask.complete(false) },
        )
    }
    if (rationale) {
        ConfirmDialog(
            title = stringResource(R.string.media_mic_rationale_title),
            body = stringResource(R.string.media_mic_rationale_body),
            confirmLabel = stringResource(R.string.media_online_allow),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = {
                rationale = false
                permission.launch(Manifest.permission.RECORD_AUDIO)
            },
            onDismiss = { rationale = false },
        )
    }
}
