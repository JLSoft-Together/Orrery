package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChatBubble
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffKind
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffLine
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffRow
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.lineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.rowsFor

private val NUMBER_WIDTH = 44.dp
private val SIGN_WIDTH = 18.dp
private val FOLD_HEIGHT = 44.dp

@Composable
fun DiffList(
    lines: List<DiffLine>,
    comments: Map<String, ReviewComment>,
    onLine: ((DiffLine, LineRef) -> Unit)?,
    modifier: Modifier = Modifier,
) {
    var openCtx by remember(lines) { mutableStateOf(emptySet<Int>()) }
    var openHunks by remember(lines) { mutableStateOf(emptySet<Int>()) }
    val rows = remember(lines, openCtx, openHunks) { rowsFor(lines, openCtx, openHunks) }
    val colors = Orrery.colors
    val baseMono = Orrery.type.mono
    val mono = remember(colors, baseMono) { baseMono.copy(fontSize = 12.5.sp, lineHeight = 17.sp, color = colors.wellInk) }
    LazyColumn(modifier.fillMaxWidth().background(colors.well).testTag("diff-list"), contentPadding = PaddingValues(bottom = 32.dp)) {
        items(
            count = rows.size,
            key = { it },
            contentType = { index ->
                when (val row = rows[index]) {
                    is DiffRow.Line -> row.line.kind
                    else -> "fold"
                }
            },
        ) { index ->
            when (val row = rows[index]) {
                is DiffRow.Fold -> FoldBar(
                    label = stringResource(R.string.v_unchanged_lines, row.count),
                    tag = "diff-fold-${row.start}",
                    onClick = { openCtx = openCtx + row.start },
                )
                is DiffRow.HunkFold -> FoldBar(
                    label = stringResource(R.string.review_hunk_show, row.count),
                    tag = "diff-hunk-fold-${row.start}",
                    onClick = { openHunks = openHunks + row.start },
                )
                is DiffRow.Line -> if (row.line.kind == DiffKind.Hunk) {
                    HunkHeader(row.line.text, mono)
                } else {
                    val ref = lineRef(row.line)
                    DiffLineRow(row.line, ref, ref?.let { comments[it.key] }, mono, if (onLine != null && ref != null) ({ onLine(row.line, ref) }) else null)
                }
            }
        }
    }
}

@Composable
private fun FoldBar(label: String, tag: String, onClick: () -> Unit) {
    val colors = Orrery.colors
    Box(
        Modifier.fillMaxWidth().height(FOLD_HEIGHT).background(colors.wellInfo.copy(alpha = 0.12f)).clickable(role = Role.Button, onClick = onClick).testTag(tag),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, style = Orrery.type.label.copy(color = colors.inkMuted))
    }
}

@Composable
private fun HunkHeader(text: String, mono: TextStyle) {
    val colors = Orrery.colors
    Text(
        text = text,
        style = mono.copy(color = colors.inkMuted, fontSize = 12.sp),
        modifier = Modifier.fillMaxWidth().background(colors.wellInfo.copy(alpha = 0.14f)).padding(horizontal = 12.dp, vertical = 5.dp),
    )
}

@Composable
private fun DiffLineRow(
    line: DiffLine,
    ref: LineRef?,
    comment: ReviewComment?,
    mono: TextStyle,
    onTap: (() -> Unit)?,
) {
    val colors = Orrery.colors
    val add = line.kind == DiffKind.Add
    val del = line.kind == DiffKind.Del
    val accent = when {
        add -> colors.wellAdd
        del -> colors.wellDel
        else -> colors.wellInk.copy(alpha = 0.5f)
    }
    val tint = when {
        add -> colors.wellAdd.copy(alpha = 0.18f)
        del -> colors.wellDel.copy(alpha = 0.2f)
        else -> null
    }
    var modifier = Modifier.fillMaxWidth()
    if (tint != null) modifier = modifier.background(tint)
    if (onTap != null && ref != null) modifier = modifier.clickable(role = Role.Button, onClick = onTap).testTag("diff-line-${ref.key}")
    Column(modifier.padding(vertical = 1.dp)) {
        Row(verticalAlignment = Alignment.Top) {
            Text(
                text = (line.newNo ?: line.oldNo)?.toString().orEmpty(),
                style = mono.copy(fontSize = 11.sp, color = accent, textAlign = TextAlign.End),
                modifier = Modifier.width(NUMBER_WIDTH),
            )
            Text(
                text = if (add) "+" else if (del) "−" else " ",
                style = mono.copy(color = accent, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center),
                modifier = Modifier.width(SIGN_WIDTH),
            )
            Text(text = line.text, style = mono, modifier = Modifier.weight(1f))
            if (comment != null && ref != null) {
                Icon(
                    imageVector = Icons.Rounded.ChatBubble,
                    contentDescription = stringResource(R.string.review_has_comment),
                    tint = colors.wellInfo,
                    modifier = Modifier.padding(start = 4.dp, end = 8.dp, top = 2.dp).size(14.dp).testTag("review-mark-${ref.key}"),
                )
            }
        }
        if (comment != null) {
            Text(
                text = comment.text,
                style = mono.copy(fontSize = 12.5.sp),
                modifier = Modifier
                    .padding(start = 62.dp, end = 8.dp, top = 2.dp, bottom = 4.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(colors.wellInfo.copy(alpha = 0.16f))
                    .padding(horizontal = 8.dp, vertical = 4.dp),
            )
        }
    }
}
