package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToIndex
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.domain.ChatAi
import dev.ccm.orrery.remote.feature.chat.domain.ChatFacts
import dev.ccm.orrery.remote.feature.chat.domain.ChatItem
import dev.ccm.orrery.remote.feature.chat.domain.ChatMe
import dev.ccm.orrery.remote.feature.chat.domain.ChatPane
import dev.ccm.orrery.remote.feature.chat.domain.PaneRail
import dev.ccm.orrery.remote.feature.chat.domain.parseMarkdown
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
class ChatPerfTest {
    @get:Rule
    val rule = createComposeRule()

    private val aiText = MARKDOWN_FIXTURE + "\n\n" + "Another paragraph with **bold**, `code`, and a [link](http://x) to make inline parsing realistic. ".repeat(3)

    private fun items(n: Int): List<ChatItem> = (0 until n).map { i ->
        if (i % 2 == 0) ChatMe("m$i", i.toLong(), 0, null, "Please continue with step $i and keep the tests green") else ChatAi("a$i", i.toLong(), 0, null, aiText)
    }

    private fun content(entries: List<ChatEntry>) = ChatContent(
        pane = ChatPane("a", "term", "Perf", PaneRail.Idle, agent = "claude"),
        project = "alpha",
        agentName = "Claude",
        contextPct = null,
        facts = ChatFacts.None,
        entries = entries,
        hasOlder = false,
        loadingOlder = false,
    )

    @Test
    fun parseAndEntryBuildCostPerRowFor2000Rows() {
        val list = items(2000)
        repeat(3) { ChatEntryCache().entries(list.take(200)) }
        val cache = ChatEntryCache()
        val start = System.nanoTime()
        val entries = cache.entries(list)
        val totalMs = (System.nanoTime() - start) / 1e6
        val perRow = totalMs / list.size
        val again = System.nanoTime()
        cache.entries(list)
        val cachedMs = (System.nanoTime() - again) / 1e6
        println("PERF entries: 2000 rows parse+inline ${"%.1f".format(totalMs)} ms, ${"%.3f".format(perRow)} ms/row, cached rebuild ${"%.2f".format(cachedMs)} ms")
        assertTrue("per row $perRow ms", perRow < 4.0)
        assertTrue("cached $cachedMs ms", cachedMs < 50.0)
        val one = System.nanoTime()
        parseMarkdown(aiText)
        println("PERF single ai parse ${"%.3f".format((System.nanoTime() - one) / 1e6)} ms")
    }

    @Test
    fun scrollingA2000RowListStaysWithinFrameBudgetOnJvm() {
        val entries = ChatEntryCache().entries(items(2000))
        rule.setContent { OrreryTheme(darkTheme = false) { ChatList(content(entries), 0L, ChatListActions({}, {})) } }
        rule.waitForIdle()
        val node = rule.onNodeWithTag("chat-list")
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
        println("PERF scroll 2000 rows, 60 jumps of 7 rows: median ${"%.1f".format(median)} ms, p95 ${"%.1f".format(p95)} ms")
        assertTrue("median $median ms", median < 250.0)
    }
}
