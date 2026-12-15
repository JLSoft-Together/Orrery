package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.kit.SkeletonLines
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState

@Composable
fun <T : Any> AsyncPanel(
    state: AsyncState<T>,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    loading: @Composable () -> Unit = { SkeletonLines(Modifier.fillMaxSize()) },
    content: @Composable (T) -> Unit,
) {
    val data = state.data
    val error = state.error
    if (!state.has || data == null) {
        Box(modifier.fillMaxSize().testTag("async-panel")) {
            if (error != null) {
                ErrorState(onRetry = onRetry, body = viewerErrorText(error).asString(), retryLabel = stringResource(R.string.v_retry))
            } else {
                loading()
            }
        }
        return
    }
    Box(modifier.fillMaxSize().testTag("async-panel")) {
        Column(Modifier.fillMaxSize()) {
            if (error != null) {
                NoticeCard(
                    tone = NoticeTone.Error,
                    title = viewerErrorText(error).asString(),
                    modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 8.dp),
                    trailing = { OrreryButton(label = stringResource(R.string.v_retry), onClick = onRetry, kind = ButtonKind.Ghost, expand = false) },
                )
            }
            Box(Modifier.weight(1f).fillMaxWidth()) { content(data) }
        }
        if (state.loading) {
            ShimmerHost(Modifier.align(Alignment.TopCenter).fillMaxWidth().height(2.dp)) {
                SkeletonBlock(Modifier.fillMaxWidth(), height = 2.dp, radius = 1.dp)
            }
        }
    }
}
