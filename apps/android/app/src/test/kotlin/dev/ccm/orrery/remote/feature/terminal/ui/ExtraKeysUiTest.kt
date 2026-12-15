package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.down
import androidx.compose.ui.test.up
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.center
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysStore
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

class MemoryKeyStore : ExtraKeysStore {
    val saved = MutableStateFlow<Map<PaneKeyKind, List<String>?>>(emptyMap())

    override fun observe(kind: PaneKeyKind): Flow<List<String>?> = saved.map { it[kind] }

    override fun write(kind: PaneKeyKind, keys: List<ExtraKey>?) {
        saved.value = saved.value + (kind to keys?.map { it.id })
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h740dp-xxhdpi")
class ExtraKeysUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val pressed = mutableListOf<ExtraKey>()

    private fun row(keys: List<ExtraKey> = ExtraKey.SCROLLING, onEdit: () -> Unit = {}) {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ExtraKeysRow(keys, StickyMods(), enabled = true, onKey = { pressed += it }, onEdit = onEdit)
            }
        }
    }

    @Test
    fun aTapOnAnArrowFiresOnceAndAHoldRepeatsAfterTheFirstDelay() {
        rule.mainClock.autoAdvance = false
        row()
        rule.onNodeWithTag("key-left").performTouchInput { down(center) }
        rule.mainClock.advanceTimeBy(100)
        assertEquals(1, pressed.size)
        rule.mainClock.advanceTimeBy(400)
        val afterDelay = pressed.size
        assertTrue("held key should repeat, got $afterDelay", afterDelay >= 2)
        rule.mainClock.advanceTimeBy(600)
        assertTrue(pressed.size > afterDelay + 3)
        assertTrue(pressed.all { it == ExtraKey.Left })
        rule.onNodeWithTag("key-left").performTouchInput { up() }
        val stopped = pressed.size
        rule.mainClock.advanceTimeBy(1000)
        assertEquals(stopped, pressed.size)
    }

    @Test
    fun aQuickTapOnAnArrowFiresExactlyOnce() {
        rule.mainClock.autoAdvance = false
        row()
        rule.onNodeWithTag("key-up").performTouchInput {
            down(center)
            up()
        }
        rule.mainClock.advanceTimeBy(1500)
        assertEquals(listOf(ExtraKey.Up), pressed)
    }

    @Test
    fun nonRepeatingKeysFireOncePerClick() {
        row()
        rule.onNodeWithTag("key-esc").performClick()
        rule.onNodeWithTag("key-ctrl-c").performScrollTo().performClick()
        rule.onNodeWithTag("key-enter").performClick()
        assertEquals(listOf(ExtraKey.Esc, ExtraKey.CtrlC, ExtraKey.Enter), pressed)
    }

    @Test
    fun theRowShowsExactlyTheChosenKeysAndTheEditButton() {
        row(listOf(ExtraKey.Esc, ExtraKey.Pipe))
        rule.onNodeWithTag("key-esc").assertIsDisplayed()
        rule.onNodeWithTag("key-pipe").performScrollTo().assertIsDisplayed()
        rule.onAllNodesWithTag("key-tab").assertCountEquals(0)
        rule.onNodeWithTag("keys-edit").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun editButtonOpensTheCustomizer() {
        var edits = 0
        row(onEdit = { edits++ })
        rule.onNodeWithTag("keys-edit").performScrollTo().performClick()
        assertEquals(1, edits)
    }

    private fun openPane(store: MemoryKeyStore = MemoryKeyStore(), agent: Boolean = true): TerminalHarness {
        val context = if (agent) ctx() else ctx(pane().copy(agent = null))
        return TerminalHarness(context, keyStore = store).also { it.show(rule) }
    }

    @Test
    fun customizerAddsMovesRemovesAndPersistsPerPaneKind() {
        val store = MemoryKeyStore()
        openPane(store)
        rule.onNodeWithTag("keys-edit").performScrollTo().performClick()
        rule.onNodeWithTag("keys-sheet").assertIsDisplayed()
        rule.onNodeWithTag("keys-add-home").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(ExtraKey.SCROLLING.map { it.id } + "home", store.saved.value[PaneKeyKind.Agent])
        rule.onNodeWithTag("keys-up-home").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(ExtraKey.SCROLLING.map { it.id }.dropLast(1) + "home" + "ctrl-c", store.saved.value[PaneKeyKind.Agent])
        rule.onNodeWithTag("keys-remove-esc").performScrollTo().performClick()
        rule.waitForIdle()
        assertTrue("esc" !in store.saved.value[PaneKeyKind.Agent].orEmpty())
        assertEquals(null, store.saved.value[PaneKeyKind.Shell])
    }

    @Test
    fun resetReturnsToTheDefaultSet() {
        val store = MemoryKeyStore()
        openPane(store)
        rule.onNodeWithTag("keys-edit").performScrollTo().performClick()
        rule.onNodeWithTag("keys-add-home").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("keys-reset").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(null, store.saved.value[PaneKeyKind.Agent])
        rule.onNodeWithTag("keys-avail-home").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun shellPaneStartsWithTheShellSet() {
        openPane(agent = false)
        rule.onNodeWithTag("key-ctrl-d").assertExists()
        assertEquals(ExtraKeysConfig.SHELL_DEFAULT.size > ExtraKey.SCROLLING.size, true)
    }
}
