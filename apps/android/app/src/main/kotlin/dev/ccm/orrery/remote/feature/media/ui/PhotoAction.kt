package dev.ccm.orrery.remote.feature.media.ui

import android.Manifest
import android.content.pm.PackageManager
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AddAPhoto
import androidx.compose.material.icons.outlined.PhotoCamera
import androidx.compose.material.icons.outlined.PhotoLibrary
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.core.content.ContextCompat

import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryRoundButton
import dev.ccm.orrery.remote.core.kit.RoundTone
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.media.data.AndroidImageIo

@Composable
fun PhotoAction(
    vm: MediaViewModel,
    root: String?,
    enabled: Boolean,
    onPath: (String) -> Unit,
    onToast: (UiText) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val toast by rememberUpdatedState(onToast)
    val path by rememberUpdatedState(onPath)
    val activeRoot by rememberUpdatedState(root.orEmpty())
    LaunchedEffect(vm) { vm.runner.toasts.collect { toast(it.text) } }
    LaunchedEffect(vm) { vm.paths.collect { path(it) } }
    val context = LocalContext.current
    var sheet by rememberSaveable { mutableStateOf(false) }
    var shot by rememberSaveable { mutableStateOf<String?>(null) }
    val gallery = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri: Uri? ->
        vm.send(activeRoot, uri?.toString())
    }
    val camera = rememberLauncherForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        val taken = shot
        shot = null
        if (taken != null) { if (ok) vm.send(activeRoot, taken) else vm.discard(taken) }
    }
    val launchCamera = {
        val uri = AndroidImageIo.cameraUri(context)
        shot = uri.toString()
        camera.launch(uri)
    }
    val cameraPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) launchCamera() else vm.cameraDenied()
    }
    if (!ui.available || root.isNullOrEmpty()) return
    OrreryRoundButton(
        icon = Icons.Outlined.AddAPhoto,
        contentDescription = stringResource(if (ui.busy) R.string.media_sending else R.string.media_photo),
        onClick = if (enabled && !ui.busy) ({ sheet = true }) else null,
        modifier = modifier.testTag("chat-photo"),
        busy = ui.busy,
    )
    if (sheet) {
        OrreryBottomSheet(onDismiss = { sheet = false }) {
            ListRow(
                title = stringResource(R.string.media_take_photo),
                leading = { Icon(Icons.Outlined.PhotoCamera, contentDescription = null, tint = Orrery.colors.inkMuted) },
                onClick = {
                    sheet = false
                    val granted = ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
                    if (granted) launchCamera() else cameraPermission.launch(Manifest.permission.CAMERA)
                },
                modifier = Modifier.testTag("photo-camera"),
            )
            ListRow(
                title = stringResource(R.string.media_choose_photo),
                leading = { Icon(Icons.Outlined.PhotoLibrary, contentDescription = null, tint = Orrery.colors.inkMuted) },
                onClick = {
                    sheet = false
                    gallery.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                },
                modifier = Modifier.testTag("photo-gallery"),
            )
        }
    }
    if (ui.offerRoot != null) {
        ConfirmDialog(
            title = stringResource(R.string.media_ignore_title),
            body = stringResource(R.string.media_ignore_body),
            confirmLabel = stringResource(R.string.media_ignore_add),
            cancelLabel = stringResource(R.string.media_ignore_skip),
            onConfirm = vm::acceptIgnore,
            onDismiss = vm::declineIgnore,
        )
    }
}
