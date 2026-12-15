package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.outlined.ImageNotSupported
import androidx.compose.material.icons.outlined.UnfoldMore
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffDoc
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffLine
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewDraft
import dev.ccm.orrery.remote.feature.viewers.ui.AsyncPanel
import kotlinx.coroutines.flow.MutableStateFlow

private class EditTarget(val line: DiffLine, val ref: LineRef)

@Composable
fun DiffPanel(vm: DiffPanelViewModel, review: ReviewViewModel?, modifier: Modifier = Modifier) {
    val state by vm.state.collectAsStateWithLifecycle()
    val reviewable = review != null && vm.request.reviewable
    val drafts = remember(review) { review?.draft ?: MutableStateFlow(ReviewDraft()) }
    val draft by drafts.collectAsStateWithLifecycle()
    val path = vm.request.path
    val comments = remember(draft, path) { if (reviewable) draft.forPath(path) else emptyMap() }
    var edit by remember { mutableStateOf<EditTarget?>(null) }
    AsyncPanel(state, onRetry = vm::retry, modifier = modifier.testTag("diff-panel")) { doc ->
        DiffDocView(doc, comments, if (reviewable) ({ line, ref -> edit = EditTarget(line, ref) }) else null)
    }
    val target = edit
    if (target != null && review != null) {
        val existing = draft.at(path, target.ref)
        ReviewSheet(
            title = if (target.ref.old) stringResource(R.string.review_old_line_title, target.ref.no) else stringResource(R.string.review_line_title, target.ref.no),
            code = target.line.text,
            initial = existing?.text.orEmpty(),
            onSave = { text ->
                review.put(ReviewComment(path, target.ref.old, target.ref.no, target.line.text, text))
                edit = null
            },
            onRemove = {
                review.remove(path, target.ref)
                edit = null
            },
            onDismiss = { edit = null },
        )
    }
}

@Composable
private fun DiffDocView(doc: DiffDoc, comments: Map<String, ReviewComment>, onLine: ((DiffLine, LineRef) -> Unit)?) {
    when (doc) {
        DiffDoc.Binary -> DiffEmpty(Icons.Outlined.ImageNotSupported, R.string.v_diff_binary)
        DiffDoc.TooLarge -> DiffEmpty(Icons.Outlined.UnfoldMore, R.string.v_diff_too_large)
        DiffDoc.Empty -> DiffEmpty(Icons.Outlined.CheckCircleOutline, R.string.v_diff_empty)
        is DiffDoc.Text -> Column(Modifier.fillMaxSize()) {
            Row(Modifier.padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 10.dp)) {
                OrreryChip(tone = ChipTone.Done, icon = Icons.Rounded.Add, label = stringResource(R.string.diff_added, doc.stats.added), modifier = Modifier.testTag("diff-added"))
                OrreryChip(tone = ChipTone.Error, icon = Icons.Rounded.Remove, label = stringResource(R.string.diff_removed, doc.stats.removed), modifier = Modifier.padding(start = 8.dp).testTag("diff-removed"))
            }
            DiffList(doc.lines, comments, onLine, Modifier.weight(1f))
        }
    }
}

@Composable
private fun DiffEmpty(icon: androidx.compose.ui.graphics.vector.ImageVector, text: Int) {
    EmptyState(
        title = stringResource(text),
        art = { Icon(icon, contentDescription = null, tint = Orrery.colors.inkMuted, modifier = Modifier.padding(8.dp)) },
    )
}
