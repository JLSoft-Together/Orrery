package dev.ccm.orrery.remote.feature.pairing.ui

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLifecycleOwner
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pairing.data.QrAnalyzer
import java.util.concurrent.Executors

enum class CameraAccess { Unknown, Granted, Rationale, Blocked, Missing }

private fun Context.activity(): Activity? {
    var current: Context? = this
    while (current is ContextWrapper) {
        if (current is Activity) return current
        current = current.baseContext
    }
    return null
}

fun openAppSettings(context: Context) {
    val intent = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    runCatching { context.startActivity(intent) }
}

class CameraPermission(val access: CameraAccess, val request: () -> Unit)

@Composable
fun rememberCameraPermission(): CameraPermission {
    val context = LocalContext.current
    val hasCamera = remember { context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY) }
    fun granted() = ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
    var access by rememberSaveable {
        mutableStateOf(
            when {
                !hasCamera -> CameraAccess.Missing
                granted() -> CameraAccess.Granted
                else -> CameraAccess.Unknown
            },
        )
    }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        val activity = context.activity()
        access = when {
            ok -> CameraAccess.Granted
            activity != null && activity.shouldShowRequestPermissionRationale(Manifest.permission.CAMERA) -> CameraAccess.Rationale
            else -> CameraAccess.Blocked
        }
    }
    return CameraPermission(access) {
        if (access == CameraAccess.Blocked) openAppSettings(context) else launcher.launch(Manifest.permission.CAMERA)
    }
}

@Composable
fun QrCameraPreview(onText: (String) -> Unit, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val latest by rememberUpdatedState(onText)
    val previewView = remember { PreviewView(context).apply { scaleType = PreviewView.ScaleType.FILL_CENTER } }
    DisposableEffect(owner) {
        val executor = Executors.newSingleThreadExecutor()
        val analyzer = QrAnalyzer { text -> previewView.post { latest(text) } }
        val future = ProcessCameraProvider.getInstance(context)
        var provider: ProcessCameraProvider? = null
        future.addListener({
            val camera = runCatching { future.get() }.getOrNull() ?: return@addListener
            provider = camera
            val preview = Preview.Builder().build().also { it.surfaceProvider = previewView.surfaceProvider }
            val analysis = ImageAnalysis.Builder()
                .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                .build()
                .also { it.setAnalyzer(executor, analyzer) }
            runCatching {
                camera.unbindAll()
                camera.bindToLifecycle(owner, CameraSelector.DEFAULT_BACK_CAMERA, preview, analysis)
            }
        }, ContextCompat.getMainExecutor(context))
        onDispose {
            provider?.unbindAll()
            analyzer.close()
            executor.shutdown()
        }
    }
    val accent = Orrery.colors.accent
    val stroke = Orrery.spacing.xs
    val arm = Orrery.spacing.xxl - Orrery.spacing.xs
    Box(modifier) {
        AndroidView(factory = { previewView }, modifier = Modifier.fillMaxSize())
        Canvas(Modifier.fillMaxSize()) {
            val side = size.minDimension * 0.62f
            val left = (size.width - side) / 2
            val top = (size.height - side) / 2
            val len = arm.toPx()
            val width = stroke.toPx()
            val corners = listOf(
                Triple(Offset(left, top), 1f, 1f),
                Triple(Offset(left + side, top), -1f, 1f),
                Triple(Offset(left, top + side), 1f, -1f),
                Triple(Offset(left + side, top + side), -1f, -1f),
            )
            for ((corner, dx, dy) in corners) {
                drawLine(accent, corner, corner + Offset(len * dx, 0f), width, StrokeCap.Round)
                drawLine(accent, corner, corner + Offset(0f, len * dy), width, StrokeCap.Round)
            }
        }
    }
}
