package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.runtime.Composable
import dev.ccm.orrery.remote.core.theme.OrreryColors
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.domain.CodeText
import dev.ccm.orrery.remote.feature.viewers.domain.HIGHLIGHT_MAX_CHARS
import dev.ccm.orrery.remote.feature.viewers.domain.TokenClass
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class CodeViewPerfTest {
    @get:Rule
    val rule = createComposeRule()

    private fun source(lines: Int, pad: String) = buildString {
        repeat(lines) { i ->
            when (i % 5) {
                0 -> append("fun h$i(a: Int): String {\n")
                1 -> append("    val r = f(\"v$i\", $i) // n$i$pad\n")
                2 -> append("    return r.trim()$pad\n")
                3 -> append("}\n")
                else -> append("\n")
            }
        }
    }

    private fun measure(label: String, text: String, highlighted: Boolean) {
        assertEquals(highlighted, text.length <= HIGHLIGHT_MAX_CHARS)
        repeat(2) { CodeText.of(text, "kt") }
        val parse = System.nanoTime()
        val code = CodeText.of(text, "kt")
        val parseMs = (System.nanoTime() - parse) / 1e6
        assertEquals(5001, code.size)
        assertEquals(highlighted, code.lines.any { line -> line.any { it.cls == TokenClass.Keyword } })

        val colors = OrreryColors.Dark
        repeat(2) { code.lines.forEach { styledLine(it, colors) } }
        val styled = System.nanoTime()
        code.lines.forEach { styledLine(it, colors) }
        val styleMs = (System.nanoTime() - styled) / 1e6

        val open = System.nanoTime()
        rule.setContent { Show(code) }
        rule.waitForIdle()
        val openMs = (System.nanoTime() - open) / 1e6

        val node = rule.onNodeWithTag("code-list")
        val stamps = ArrayList<Double>()
        var index = 0
        repeat(60) {
            index += 7
            val t = System.nanoTime()
            node.performScrollToIndex(index)
            rule.waitForIdle()
            stamps += (System.nanoTime() - t) / 1e6
        }
        val sorted = stamps.sorted()
        val median = sorted[sorted.size / 2]
        val p95 = sorted[(sorted.size * 95) / 100]
        val far = System.nanoTime()
        node.performScrollToIndex(4900)
        rule.waitForIdle()
        val farMs = (System.nanoTime() - far) / 1e6
        println("PERF code[$label] 5000 lines ${text.length} chars: tokenise ${"%.1f".format(parseMs)} ms (${"%.4f".format(parseMs / 5000)} ms/line), style ${"%.1f".format(styleMs)} ms (${"%.4f".format(styleMs / 5000)} ms/line), first composition ${"%.1f".format(openMs)} ms")
        println("PERF code[$label] scroll: 60 jumps of 7 rows median ${"%.1f".format(median)} ms (${"%.2f".format(median / 7)} ms/new row), p95 ${"%.1f".format(p95)} ms, jump to row 4900 ${"%.1f".format(farMs)} ms")
        assertTrue("open $openMs ms", openMs < 3000)
        assertTrue("median $median ms", median < 250.0)
    }

    @Composable
    private fun Show(code: CodeText) {
        OrreryTheme(darkTheme = true) { CodeView(code) }
    }

    @Test
    fun highlightedFileOfFiveThousandLines() = measure("highlighted", source(5000, ""), highlighted = true)

    @Test
    fun plainFileOverTheHighlightLimit() {
        val text = source(5000, " // " + "x".repeat(60))
        assertFalse(text.length <= HIGHLIGHT_MAX_CHARS)
        measure("plain", text, highlighted = false)
    }
}
