package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material3.Text
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import dev.ccm.orrery.remote.core.perf.TrackJank
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.baseName

private fun parentOf(path: String): String? {
    val slash = path.lastIndexOf('/')
    return if (slash > 0) path.substring(0, slash) else null
}

@Composable
fun DiffScreen(
    vm: DiffPanelViewModel,
    review: ReviewViewModel,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    TrackJank("diff")
    val snack = remember { SnackbarHostState() }
    val path = vm.request.path
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = baseName(path), subtitle = parentOf(path), onBack = onBack, backDescription = stringResource(R.string.back))
            Box(Modifier.weight(1f)) { DiffPanel(vm, review) }
            if (vm.request.reviewable) ReviewFooter(review, snack, onOpenChat)
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun DiffPagerScreen(
    paths: List<String>,
    initial: Int,
    review: ReviewViewModel,
    panelFor: @Composable (String) -> DiffPanelViewModel,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    TrackJank("diff")
    val snack = remember { SnackbarHostState() }
    val draft by review.draft.collectAsStateWithLifecycle()
    val pager = rememberPagerState(initialPage = initial.coerceIn(0, (paths.size - 1).coerceAtLeast(0))) { paths.size }
    val path = paths.getOrNull(pager.currentPage).orEmpty()
    val seen = path in draft.reviewed
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = baseName(path),
                subtitle = parentOf(path),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    Text(
                        text = stringResource(R.string.review_page, pager.currentPage + 1, paths.size),
                        style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite }.testTag("review-page"),
                    )
                    OrreryIconButton(
                        icon = if (seen) Icons.Rounded.CheckCircle else Icons.Outlined.CheckCircleOutline,
                        contentDescription = stringResource(if (seen) R.string.review_unmark else R.string.review_mark),
                        onClick = { review.toggleReviewed(path) },
                        tint = if (seen) Orrery.colors.accent else Orrery.colors.ink,
                        modifier = Modifier.testTag("review-seen"),
                    )
                },
            )
            HorizontalPager(state = pager, modifier = Modifier.weight(1f).testTag("review-pages"), beyondViewportPageCount = 1, key = { paths[it] }) { page ->
                DiffPanel(panelFor(paths[page]), review, Modifier.fillMaxSize())
            }
            ReviewFooter(review, snack, onOpenChat)
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}
