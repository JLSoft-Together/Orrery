package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.KeyboardArrowUp
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrrerySearchField
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.ReadDoc
import dev.ccm.orrery.remote.feature.terminal.domain.cyclePos
import dev.ccm.orrery.remote.feature.terminal.domain.findLines
import kotlinx.coroutines.launch

@Composable
fun ReadPage(doc: ReadDoc, title: String?, onBack: () -> Unit, onCopied: (String) -> Unit, modifier: Modifier = Modifier) {
    val c = Orrery.colors
    val list = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val clipboard = LocalClipboardManager.current
    var query by remember { mutableStateOf("") }
    var hits by remember { mutableStateOf(emptyList<Int>()) }
    var hitPos by remember { mutableIntStateOf(-1) }
    var errPos by remember { mutableIntStateOf(-1) }
    val reveal: (Int) -> Unit = { line -> scope.launch { list.animateScrollToItem(maxOf(0, line - 3)) } }
    val copied = stringResource(R.string.read_copied)
    Column(modifier.fillMaxSize().background(c.canvas)) {
        OrreryTopBar(
            title = title ?: stringResource(R.string.read_title),
            onBack = onBack,
            backDescription = stringResource(R.string.read_back),
            modifier = Modifier.testTag("read-top"),
        ) {
            OrreryIconButton(
                Icons.Rounded.ErrorOutline,
                stringResource(if (doc.errors.isEmpty()) R.string.read_no_error else R.string.read_jump_error),
                onClick = {
                    val errors = doc.errors
                    val pos = if (errPos < 0) errors.size - 1 else cyclePos(errors.size, errPos, forward = false)
                    errPos = pos
                    reveal(errors[pos])
                },
                enabled = doc.errors.isNotEmpty(),
                modifier = Modifier.testTag("read-error"),
            )
            OrreryIconButton(
                Icons.Rounded.ContentCopy,
                stringResource(R.string.read_copy_all),
                onClick = {
                    clipboard.setText(AnnotatedString(doc.text))
                    onCopied(copied)
                },
                enabled = !doc.isEmpty,
                modifier = Modifier.testTag("read-copy"),
            )
        }
        Row(Modifier.padding(start = 12.dp, top = 8.dp, end = 4.dp, bottom = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) {
                OrrerySearchField(
                    value = query,
                    onValueChange = { value ->
                        query = value
                        hits = findLines(doc.lines, value)
                        hitPos = if (hits.isEmpty()) -1 else 0
                        hits.firstOrNull()?.let(reveal)
                    },
                    placeholder = stringResource(R.string.read_search),
                    clearDescription = stringResource(R.string.read_search),
                    modifier = Modifier.testTag("read-search"),
                )
            }
            val step: (Boolean) -> Unit = { forward ->
                val pos = cyclePos(hits.size, hitPos, forward)
                hitPos = pos
                reveal(hits[pos])
            }
            OrreryIconButton(Icons.Rounded.KeyboardArrowUp, stringResource(R.string.read_prev), { step(false) }, enabled = hits.isNotEmpty(), modifier = Modifier.testTag("read-prev"))
            OrreryIconButton(Icons.Rounded.KeyboardArrowDown, stringResource(R.string.read_next), { step(true) }, enabled = hits.isNotEmpty(), modifier = Modifier.testTag("read-next"))
        }
        if (query.isNotBlank()) {
            Text(
                if (hits.isEmpty()) stringResource(R.string.read_no_match) else stringResource(R.string.read_match_count, hitPos + 1, hits.size),
                modifier = Modifier.padding(horizontal = 16.dp).testTag("read-count"),
                style = Orrery.type.caption.copy(color = c.inkMuted),
            )
        }
        if (doc.isEmpty) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(stringResource(R.string.read_empty), modifier = Modifier.testTag("read-empty"), style = Orrery.type.body.copy(color = c.inkMuted))
            }
            return@Column
        }
        val current = if (hitPos >= 0) hits[hitPos] else -1
        val hitSet = remember(hits) { hits.toSet() }
        val errorSet = remember(doc) { doc.errors.toSet() }
        val q = query.trim()
        SelectionContainer(Modifier.weight(1f)) {
            LazyColumn(
                state = list,
                modifier = Modifier.fillMaxSize().testTag("read-scroll"),
                contentPadding = PaddingValues(start = 12.dp, top = 4.dp, end = 12.dp, bottom = 24.dp),
            ) {
                itemsIndexed(doc.lines) { i, line -> ReadLine(line, i in hitSet, i == current, i in errorSet, q) }
                item { Spacer(Modifier.navigationBarsPadding()) }
            }
        }
    }
}

@Composable
private fun ReadLine(text: String, hit: Boolean, now: Boolean, error: Boolean, query: String) {
    val c = Orrery.colors
    if (text.isEmpty()) {
        Spacer(Modifier.height(10.dp))
        return
    }
    val style = Orrery.type.mono.copy(fontSize = 13.sp, lineHeight = 18.sp, color = if (error) c.error else c.ink)
    val body = if (hit) highlight(text, query, c.accent.copy(alpha = if (now) 0.55f else 0.25f)) else AnnotatedString(text)
    val mark = if (error) {
        Modifier.drawBehind { drawLine(c.error, Offset(0f, 0f), Offset(0f, size.height), 2.dp.toPx()) }.padding(start = 6.dp)
    } else {
        Modifier
    }
    Row(Modifier.fillMaxWidth().then(mark)) {
        Spacer(Modifier.width(0.dp))
        Text(body, style = style)
    }
}

private fun highlight(text: String, query: String, color: androidx.compose.ui.graphics.Color): AnnotatedString = buildAnnotatedString {
    val q = query.lowercase()
    val lower = text.lowercase()
    var from = 0
    while (q.isNotEmpty()) {
        val at = lower.indexOf(q, from)
        if (at < 0) break
        append(text.substring(from, at))
        withStyle(SpanStyle(background = color)) { append(text.substring(at, at + q.length)) }
        from = at + q.length
    }
    if (from < text.length) append(text.substring(from))
}
