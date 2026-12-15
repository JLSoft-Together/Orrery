package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun EmptyState(
    title: String,
    modifier: Modifier = Modifier,
    body: String? = null,
    art: (@Composable () -> Unit)? = null,
    actions: @Composable ColumnScope.() -> Unit = {},
) {
    Box(modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        Column(
            modifier = Modifier.verticalScroll(rememberScrollState()).padding(Orrery.spacing.xxl),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (art != null) art() else OrbitMark(size = 112.dp)
            Spacer(Modifier.height(8.dp))
            Text(text = title, style = Orrery.type.title, textAlign = TextAlign.Center)
            if (body != null) Text(text = body, style = Orrery.type.body.copy(color = Orrery.colors.inkMuted), textAlign = TextAlign.Center)
            actions()
        }
    }
}

@Composable
fun ErrorState(
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    title: String = stringResource(R.string.kit_error_title),
    body: String? = null,
    retryLabel: String = stringResource(R.string.retry),
) {
    EmptyState(
        title = title,
        modifier = modifier,
        body = body,
        art = { Icon(Icons.Outlined.ErrorOutline, contentDescription = null, modifier = Modifier.size(48.dp), tint = Orrery.colors.error) },
    ) {
        OrreryButton(label = retryLabel, onClick = onRetry, kind = ButtonKind.Secondary, expand = false)
    }
}

@Composable
fun LoadingState(modifier: Modifier = Modifier, rows: Int = 5) {
    val label = stringResource(R.string.kit_loading)
    SkeletonRows(modifier = modifier.fillMaxSize().semantics { contentDescription = label }, count = rows)
}

enum class NoticeTone { Error, Warning, Info }

@Composable
fun NoticeCard(
    tone: NoticeTone,
    title: String,
    modifier: Modifier = Modifier,
    body: String? = null,
    icon: ImageVector? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    val colors = Orrery.colors
    val target = when (tone) {
        NoticeTone.Error -> colors.error
        NoticeTone.Warning -> colors.waiting
        NoticeTone.Info -> colors.info
    }
    val glyph = icon ?: when (tone) {
        NoticeTone.Error -> Icons.Outlined.ErrorOutline
        NoticeTone.Warning -> Icons.Rounded.WarningAmber
        NoticeTone.Info -> Icons.Outlined.Shield
    }
    val tint by animateColorAsState(target, Orrery.motion.base(), label = "notice")
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(tint.copy(alpha = 0.1f), form)
            .border(Orrery.shape.hairline, tint.copy(alpha = 0.38f), form)
            .padding(12.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Icon(glyph, contentDescription = null, modifier = Modifier.size(20.dp), tint = tint)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(text = title, style = Orrery.type.bodyStrong)
            if (body != null) Text(text = body, style = Orrery.type.caption)
        }
        if (trailing != null) trailing()
    }
}
