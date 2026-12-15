package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.RateReview
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun ReviewFooter(review: ReviewViewModel, snack: SnackbarHostState, onOpenChat: (String) -> Unit, modifier: Modifier = Modifier) {
    val draft by review.draft.collectAsStateWithLifecycle()
    val pick by review.pick.collectAsStateWithLifecycle()
    ToastEffect(review.toasts, snack)
    LaunchedEffect(review) { review.opens.collect(onOpenChat) }
    if (draft.count > 0) {
        Column(modifier.fillMaxWidth().background(Orrery.colors.surface).navigationBarsPadding()) {
            HorizontalDivider(color = Orrery.colors.line)
            Row(Modifier.padding(start = 16.dp, end = 12.dp, top = 6.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Icon(Icons.Outlined.RateReview, contentDescription = null, tint = Orrery.colors.accent)
                Text(
                    text = pluralStringResource(R.plurals.review_count, draft.count, draft.count),
                    style = Orrery.type.titleSmall,
                    modifier = Modifier.weight(1f).padding(start = 8.dp).semantics { liveRegion = LiveRegionMode.Polite }.testTag("review-count"),
                )
                OrreryButton(label = stringResource(R.string.review_send), onClick = review::send, expand = false, modifier = Modifier.testTag("review-send"))
            }
        }
    }
    val panes = pick
    if (panes != null) {
        OrreryBottomSheet(onDismiss = review::dismissPick) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
                Text(stringResource(R.string.review_pick_agent), style = Orrery.type.title, modifier = Modifier.padding(bottom = 8.dp))
                for (pane in panes) {
                    ListRow(
                        title = pane.title,
                        subtitle = pane.branch,
                        leading = { Icon(Icons.Outlined.SmartToy, contentDescription = null, tint = Orrery.colors.inkMuted) },
                        onClick = { review.pickPane(pane.key) },
                        modifier = Modifier.padding(bottom = 8.dp).testTag("review-pane-${pane.key}"),
                    )
                }
            }
        }
    }
}
