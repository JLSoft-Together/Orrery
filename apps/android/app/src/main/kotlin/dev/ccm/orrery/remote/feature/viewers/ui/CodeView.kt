package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.KeyboardArrowUp
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryColors
import dev.ccm.orrery.remote.feature.viewers.domain.CodeText
import dev.ccm.orrery.remote.feature.viewers.domain.TokenClass
import dev.ccm.orrery.remote.feature.viewers.domain.TokenLine
import dev.ccm.orrery.remote.feature.viewers.domain.cycle
import dev.ccm.orrery.remote.feature.viewers.domain.scrollTarget

val CODE_LINE_HEIGHT: Dp = 20.dp
val CODE_GUTTER: Dp = 48.dp
const val CODE_MAX_COLUMNS = 4000

fun syntaxColor(colors: OrreryColors, cls: TokenClass) = when (cls) {
    TokenClass.Plain -> colors.wellInk
    TokenClass.Comment -> colors.synComment
    TokenClass.Keyword -> colors.synKeyword
    TokenClass.Str -> colors.synString
    TokenClass.Number -> colors.synNumber
    TokenClass.Type -> colors.synType
    TokenClass.Attr -> colors.synAttr
    TokenClass.Meta -> colors.synMeta
}

fun styledLine(line: TokenLine, colors: OrreryColors): AnnotatedString {
    if (line.size == 1 && line[0].cls == TokenClass.Plain) return AnnotatedString(line[0].text)
    return buildAnnotatedString {
        for (token in line) {
            if (token.cls == TokenClass.Plain) {
                append(token.text)
            } else {
                pushStyle(SpanStyle(color = syntaxColor(colors, token.cls)))
                append(token.text)
                pop()
            }
        }
    }
}

@Composable
fun CodeView(code: CodeText, modifier: Modifier = Modifier, initialLine: Int? = null) {
    var query by rememberSaveable { mutableStateOf("") }
    var current by remember { mutableIntStateOf(0) }
    val hits = remember(code, query) { code.hits(query) }
    val state = rememberLazyListState(initialFirstVisibleItemIndex = initialLine?.let { scrollTarget(it).coerceIn(0, maxOf(0, code.size - 1)) } ?: 0)
    LaunchedEffect(hits, current) {
        if (hits.isNotEmpty()) state.animateScrollToItem(scrollTarget(hits[current.coerceIn(0, hits.size - 1)]))
    }
    Column(modifier.fillMaxSize()) {
        FindBar(
            query = query,
            onQuery = {
                query = it
                current = 0
            },
            hits = hits.size,
            current = current,
            onStep = { delta -> current = cycle(current, delta, hits.size) },
        )
        val activeLine = if (hits.isEmpty()) initialLine ?: -1 else hits[current.coerceIn(0, hits.size - 1)]
        CodeLines(code, state, hits.toHashSet(), activeLine, Modifier.weight(1f))
    }
}

@Composable
private fun FindBar(query: String, onQuery: (String) -> Unit, hits: Int, current: Int, onStep: (Int) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(start = 12.dp, end = 4.dp, top = 6.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        OrreryTextField(
            value = query,
            onValueChange = onQuery,
            placeholder = stringResource(R.string.v_find_in_file),
            leading = { Icon(Icons.Outlined.Search, contentDescription = null, tint = Orrery.colors.inkMuted) },
            modifier = Modifier.weight(1f).testTag("find-field"),
        )
        if (query.isNotEmpty()) {
            Text(
                text = if (hits == 0) stringResource(R.string.v_no_matches) else "${current + 1}/$hits",
                style = Orrery.type.caption,
                modifier = Modifier.padding(horizontal = 6.dp).testTag("find-count"),
            )
            OrreryIconButton(Icons.Rounded.KeyboardArrowUp, stringResource(R.string.v_prev_match), { onStep(-1) }, enabled = hits > 0)
            OrreryIconButton(Icons.Rounded.KeyboardArrowDown, stringResource(R.string.v_next_match), { onStep(1) }, enabled = hits > 0)
        }
    }
}

@Composable
private fun CodeLines(code: CodeText, state: LazyListState, hits: Set<Int>, active: Int, modifier: Modifier) {
    val colors = Orrery.colors
    val mono = Orrery.type.mono.copy(fontSize = 13.sp, lineHeight = 20.sp, color = colors.wellInk)
    val gutterStyle = mono.copy(fontSize = 11.sp, color = colors.wellInk.copy(alpha = 0.5f), textAlign = TextAlign.End)
    val measurer: TextMeasurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val charWidth = remember(measurer, mono, density) { with(density) { measurer.measure("0", mono).size.width.toDp() } }
    BoxWithConstraints(modifier.fillMaxWidth().background(colors.well).testTag("code-view")) {
        val width = (CODE_GUTTER + charWidth * minOf(code.longest, CODE_MAX_COLUMNS) + 24.dp).coerceAtLeast(maxWidth)
        Box(Modifier.fillMaxSize().horizontalScroll(rememberScrollState())) {
            LazyColumn(state = state, modifier = Modifier.width(width).fillMaxSize().testTag("code-list")) {
                itemsIndexed(code.lines, key = { index, _ -> index }) { index, line ->
                    val tint = when {
                        index == active -> colors.accent.copy(alpha = 0.32f)
                        index in hits -> colors.accent.copy(alpha = 0.14f)
                        else -> null
                    }
                    CodeRow(index, line, mono, gutterStyle, tint)
                }
            }
        }
    }
}

@Composable
private fun CodeRow(index: Int, line: TokenLine, mono: TextStyle, gutter: TextStyle, tint: Color?) {
    val colors = Orrery.colors
    val text = remember(line, colors) { styledLine(line, colors) }
    Row(
        Modifier.fillMaxWidth().height(CODE_LINE_HEIGHT).then(if (tint != null) Modifier.background(tint) else Modifier),
        horizontalArrangement = Arrangement.Start,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = (index + 1).toString(),
            style = gutter,
            maxLines = 1,
            modifier = Modifier.width(CODE_GUTTER).padding(end = 8.dp),
        )
        Text(text = text, style = mono, softWrap = false, maxLines = 1, overflow = TextOverflow.Clip)
    }
}
