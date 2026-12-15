package dev.ccm.orrery.remote.core.bootstrap

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

const val BOOT_RETRY_TAG = "boot_retry"
const val BOOT_SPLASH_TAG = "boot_splash"

@Composable
fun BootSplash() {
    val pulse by rememberInfiniteTransition(label = "boot").animateFloat(
        initialValue = 0.35f,
        targetValue = 0.8f,
        animationSpec = infiniteRepeatable(tween(Orrery.motion.pulseMs), RepeatMode.Reverse),
        label = "boot-pulse",
    )
    val colors = Orrery.colors
    val shape = RoundedCornerShape(Orrery.shape.card)
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.canvas)
            .safeDrawingPadding()
            .padding(Orrery.shape.pad)
            .testTag(BOOT_SPLASH_TAG),
        verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
    ) {
        Box(Modifier.fillMaxWidth(0.45f).height(28.dp).alpha(pulse).background(colors.raised, shape))
        repeat(3) {
            Box(Modifier.fillMaxWidth().height(64.dp).alpha(pulse).background(colors.surface, shape))
        }
    }
}

@Composable
fun BootFailedScreen(busy: Boolean, onRetry: () -> Unit) {
    val colors = Orrery.colors
    Box(
        modifier = Modifier.fillMaxSize().background(colors.canvas).safeDrawingPadding(),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier.widthIn(max = 420.dp).padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(Icons.Outlined.ErrorOutline, contentDescription = null, tint = colors.error, modifier = Modifier.size(32.dp))
            Spacer(Modifier.height(12.dp))
            Text(
                text = stringResource(R.string.boot_failed_title),
                color = colors.ink,
                fontSize = 22.sp,
                fontWeight = FontWeight.SemiBold,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(12.dp))
            Text(
                text = stringResource(R.string.boot_failed_body),
                color = colors.inkMuted,
                fontSize = 15.sp,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(24.dp))
            Button(
                onClick = { if (!busy) onRetry() },
                enabled = !busy,
                colors = ButtonDefaults.buttonColors(containerColor = colors.accent, contentColor = colors.onAccent),
                modifier = Modifier.height(Orrery.shape.touch).testTag(BOOT_RETRY_TAG),
            ) {
                if (busy) {
                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp, color = colors.onAccent)
                } else {
                    Text(stringResource(R.string.boot_retry))
                }
            }
        }
    }
}
