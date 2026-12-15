package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.kit.OrreryCodeBlock
import dev.ccm.orrery.remote.core.kit.OrreryDivider
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryColors
import dev.ccm.orrery.remote.feature.chat.domain.MdBlock
import dev.ccm.orrery.remote.feature.chat.domain.MdCode
import dev.ccm.orrery.remote.feature.chat.domain.MdHeading
import dev.ccm.orrery.remote.feature.chat.domain.MdList
import dev.ccm.orrery.remote.feature.chat.domain.MdPara
import dev.ccm.orrery.remote.feature.chat.domain.MdQuote
import dev.ccm.orrery.remote.feature.chat.domain.MdRule
import dev.ccm.orrery.remote.feature.chat.domain.MdRun
import dev.ccm.orrery.remote.feature.chat.domain.MdStyle

@Composable
fun chatBodyStyle(): TextStyle = Orrery.type.body.copy(fontSize = 16.5.sp, lineHeight = 26.sp)

fun annotate(runs: List<MdRun>, base: TextStyle, colors: OrreryColors, mono: SpanStyle): AnnotatedString = buildAnnotatedString {
    for (run in runs) {
        val styles = run.styles
        var style = SpanStyle()
        if (MdStyle.Bold in styles) style = style.copy(fontWeight = FontWeight.SemiBold)
        if (MdStyle.Italic in styles) style = style.copy(fontStyle = FontStyle.Italic)
        if (MdStyle.Link in styles) style = style.copy(color = colors.accentInk, textDecoration = TextDecoration.Underline)
        if (MdStyle.Code in styles) {
            style = style.merge(mono).copy(fontSize = base.fontSize * 0.82f, background = colors.raised)
            withStyle(style) { append(" ${run.text} ") }
        } else {
            withStyle(style) { append(run.text) }
        }
    }
}

@Composable
fun MdText(runs: List<MdRun>, style: TextStyle, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val mono = Orrery.type.mono
    val text = remember(runs, style, colors, mono) {
        annotate(runs, style, colors, SpanStyle(fontFamily = mono.fontFamily))
    }
    Text(text = text, style = style, modifier = modifier)
}

@Composable
fun ChatMarkdown(blocks: List<MdBlock>, modifier: Modifier = Modifier, copyLabel: String? = null, onCopyCode: ((String) -> Unit)? = null) {
    val base = chatBodyStyle()
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        for (block in blocks) MdBlockView(block, base, copyLabel, onCopyCode)
    }
}

@Composable
private fun MdBlockView(block: MdBlock, base: TextStyle, copyLabel: String?, onCopyCode: ((String) -> Unit)?) {
    val colors = Orrery.colors
    when (block) {
        is MdPara -> MdText(block.runs, base)
        is MdHeading -> {
            val size = when (block.level) {
                1 -> 21.sp
                2 -> 19.sp
                else -> 17.sp
            }
            MdText(block.runs, base.copy(fontSize = size, fontWeight = FontWeight.SemiBold, lineHeight = size * 1.35f))
        }
        is MdList -> Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            block.runs.forEachIndexed { index, runs ->
                Row(Modifier.fillMaxWidth()) {
                    Text(
                        text = if (block.ordered) "${block.start + index}." else "•",
                        style = base.copy(color = colors.inkMuted),
                        modifier = Modifier.width(24.dp),
                    )
                    MdText(runs, base, Modifier.weight(1f))
                }
            }
        }
        is MdQuote -> Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min)) {
            Box(Modifier.width(3.dp).fillMaxHeight().background(colors.lineStrong))
            MdText(block.runs, base.copy(color = colors.inkMuted), Modifier.padding(start = 12.dp))
        }
        is MdCode -> OrreryCodeBlock(
            code = block.code,
            lang = block.lang,
            copyLabel = copyLabel,
            onCopy = onCopyCode?.let { copy -> { copy(block.code) } },
        )
        MdRule -> OrreryDivider()
    }
}
