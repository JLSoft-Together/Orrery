package dev.ccm.orrery.remote.feature.monitor

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorScreenState
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.RenameTarget
import dev.ccm.orrery.remote.feature.monitor.domain.filterCounts
import dev.ccm.orrery.remote.feature.monitor.domain.flattenSessions
import dev.ccm.orrery.remote.feature.monitor.domain.parseActivity
import dev.ccm.orrery.remote.feature.monitor.domain.parseMonitor
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorActions
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorScreen
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailScreen
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailState
import dev.ccm.orrery.remote.feature.monitor.ui.SubagentTimelineStrip
import dev.ccm.orrery.remote.remote.store.SizeLimit
import dev.ccm.orrery.remote.remote.store.SnapshotTrim
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

fun scenarioSessions(): List<MonitorSession> = flattenSessions(parseMonitor(scenarioSnapshot()))

fun scenarioState(
    mode: ViewMode = ViewMode.Primary,
    filter: MonitorFilter = MonitorFilter.All,
    sessions: List<MonitorSession>? = scenarioSessions(),
): MonitorScreenState = MonitorScreenState(
    machineName = "Studio PC",
    mode = mode,
    filter = filter,
    sessions = sessions,
    counts = sessions?.let { filterCounts(it) }.orEmpty(),
)

fun scenarioDetail(terminalId: String): SessionDetailState {
    val projects = parseMonitor(scenarioSnapshot())
    val project = projects.first { p -> p.sessions.any { it.terminalId == terminalId } }
    return SessionDetailState(
        loading = false,
        session = project.sessions.first { it.terminalId == terminalId },
        project = project.name,
        machineName = "Studio PC",
        activity = parseActivity(scenarioSnapshot()["activity"], terminalId),
    )
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class MonitorUiTest {
    @get:Rule
    val rule = createComposeRule()

    private class Calls {
        val selected = mutableListOf<MonitorFilter>()
        val opened = mutableListOf<String>()
        val renamed = mutableListOf<String>()
        val submitted = mutableListOf<String>()
        var toggles = 0
        var retries = 0
        var dismissed = 0

        fun actions() = MonitorActions(
            onSelect = { selected.add(it) },
            onToggleMode = { toggles++ },
            onOpenDetail = { opened.add(it.terminalId) },
            onAskRename = { renamed.add(it.terminalId) },
            onRetry = { retries++ },
            onSubmitRename = { submitted.add(it) },
            onDismissRename = { dismissed++ },
        )
    }

    private fun show(state: MonitorScreenState, calls: Calls = Calls(), content: @Composable () -> Unit = {}) {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                MonitorScreen(state, NOW, calls.actions())
                content()
            }
        }
    }

    @Test
    fun cardsShowTitlesToolLineAndFilterCounts() {
        show(scenarioState())
        rule.onNodeWithText("Sửa lỗi pty.overflow").assertIsDisplayed()
        rule.onNodeWithText("Review PR #482").assertIsDisplayed()
        rule.onNodeWithText("All 5").assertIsDisplayed()
        rule.onNodeWithText("Running 2").assertIsDisplayed()
        rule.onNodeWithText("Waiting 1").assertIsDisplayed()
        rule.onNodeWithText("Idle 2").assertIsDisplayed()
        rule.onNodeWithText("▸ Xin chạy: npm test -w @ccm/collector").assertIsDisplayed()
        rule.onNodeWithText("▸ Edit, docs/design/index.html").assertIsDisplayed()
        rule.onNodeWithText("▸ 3 subagents").assertIsDisplayed()
        rule.onNodeWithText("2m").assertIsDisplayed()
    }

    @Test
    fun tappingFilterChipReportsSelection() {
        val calls = Calls()
        show(scenarioState(), calls)
        rule.onNodeWithTag("mon-filter-running").performClick()
        assertEquals(listOf(MonitorFilter.Running), calls.selected)
    }

    @Test
    fun filteredStateHidesOtherSessionsAndMarksChip() {
        show(scenarioState(filter = MonitorFilter.Running))
        rule.onNodeWithText("Review PR #482").assertDoesNotExist()
        rule.onNodeWithText("Refactor AdsGate").assertIsDisplayed()
        rule.onNodeWithTag("mon-filter-running").assertIsSelected()
    }

    @Test
    fun emptyFilterShowsHint() {
        val only = scenarioSessions().filter { it.terminalId == "t-d" }
        show(scenarioState(filter = MonitorFilter.Waiting, sessions = only))
        rule.onNodeWithText("No session in this filter").assertIsDisplayed()
    }

    @Test
    fun alternateModeGroupsByStateAndHidesFilters() {
        show(scenarioState(mode = ViewMode.Alternate))
        rule.onNodeWithTag("mon-filter-all").assertDoesNotExist()
        rule.onNodeWithText("WAITING FOR YOU, 1").assertIsDisplayed()
        rule.onNodeWithText("RUNNING, 2").assertIsDisplayed()
        rule.onNodeWithText("IDLE, 2").assertIsDisplayed()
    }

    @Test
    fun viewModeButtonToggles() {
        val calls = Calls()
        show(scenarioState(), calls)
        rule.onNodeWithTag("monitor-view-mode").performClick()
        assertEquals(1, calls.toggles)
    }

    @Test
    fun tapOpensDetailAndLongPressAsksRename() {
        val calls = Calls()
        show(scenarioState(), calls)
        rule.onNodeWithTag("mon-t-c").performClick()
        rule.onNodeWithTag("mon-t-a").performTouchInput { longClick() }
        assertEquals(listOf("t-c"), calls.opened)
        assertEquals(listOf("t-a"), calls.renamed)
    }

    @Test(timeout = 60_000)
    fun renameDialogSubmitsTrimmedAliasAndCancelDismisses() {
        val calls = Calls()
        show(scenarioState().copy(renaming = RenameTarget("t-a", "old")), calls)
        rule.onNodeWithTag("rename-field").performTextReplacement(" Deploy bot ")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(listOf("Deploy bot"), calls.submitted)
        rule.onNodeWithTag("rename-cancel").performClick()
        assertEquals(1, calls.dismissed)
    }

    @Test
    fun limitNoticeShowsSizesAndRetry() {
        val calls = Calls()
        show(scenarioState(sessions = emptyList()).copy(limit = SizeLimit("snapshot", 3_145_728, 1_048_576)), calls)
        rule.onNodeWithText("Data too large to send").assertIsDisplayed()
        rule.onNodeWithText("The computer has 3.0 MB", substring = true).assertIsDisplayed()
        rule.onNodeWithText("No sessions on the computer right now.").assertDoesNotExist()
        rule.onNodeWithTag("monitor-limit-retry").performClick()
        assertEquals(1, calls.retries)
    }

    @Test
    fun limitWithoutBytesShowsOverOneMegabyte() {
        show(scenarioState(sessions = emptyList()).copy(limit = SizeLimit("snapshot", 0, 1_048_576)))
        rule.onNodeWithText("The computer has > 1 MB", substring = true).assertIsDisplayed()
    }

    @Test
    fun trimmedNoticeAndEmptyState() {
        show(scenarioState(sessions = emptyList()).copy(trimmed = SnapshotTrim(activity = 4)))
        rule.onNodeWithText("Old data was left out to fit the size limit").assertIsDisplayed()
        rule.onNodeWithText("No sessions on the computer right now.").assertIsDisplayed()
    }

    @Test
    fun loadingStateWhileWaitingForSnapshot() {
        show(scenarioState(sessions = null))
        rule.onNodeWithContentDescription("Loading").assertIsDisplayed()
    }

    @Test
    fun loadFailedShowsErrorWithRetryInPlace() {
        val calls = Calls()
        show(scenarioState(sessions = null).copy(loadFailed = true), calls)
        rule.onNodeWithTag("monitor-load-failed").assertIsDisplayed()
        rule.onNodeWithContentDescription("Loading").assertDoesNotExist()
        rule.onNodeWithText("Retry").performClick()
        assertEquals(1, calls.retries)
    }

    @Test
    fun detailShowsFactsSubagentsActivityAndOpensTerminal() {
        val opened = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SessionDetailScreen(scenarioDetail("t-a"), onBack = {}, onOpenTerminal = { opened.add(it) }, onAskRename = {}, onSubmitRename = {}, onDismissRename = {})
            }
        }
        rule.onNodeWithText("Claude").assertIsDisplayed()
        rule.onNodeWithText("claude-code-monitor").assertIsDisplayed()
        rule.onNodeWithText("Edit, docs/design/index.html").assertIsDisplayed()
        rule.onNodeWithText("Opus 4.7, 182.0k tokens").assertIsDisplayed()
        rule.onNodeWithText("context 54%").assertIsDisplayed()
        rule.onNodeWithText("SUB-AGENTS, 2").assertIsDisplayed()
        rule.onNodeWithText("Dựng khung điện thoại").performScrollTo().assertIsDisplayed()
        rule.onNodeWithTag("act-e5").performScrollTo().assertIsDisplayed()
        rule.onNodeWithText("Bash, exit 1").performScrollTo().assertIsDisplayed()
        rule.onNodeWithTag("detail-open-terminal").performClick()
        assertEquals(listOf("t-a"), opened)
    }

    @Test
    fun detailForWaitingSessionShowsWhatItWaitsFor() {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SessionDetailScreen(scenarioDetail("t-b"), onBack = {}, onOpenTerminal = {}, onAskRename = {}, onSubmitRename = {}, onDismissRename = {})
            }
        }
        rule.onNodeWithText("WAITING FOR").assertIsDisplayed()
        rule.onNodeWithText("Xin chạy: npm test -w @ccm/collector").assertIsDisplayed()
        rule.onNodeWithText("No sub-agents").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun detailForMissingSessionShowsEmptyState() {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SessionDetailScreen(SessionDetailState(loading = false), onBack = {}, onOpenTerminal = {}, onAskRename = {}, onSubmitRename = {}, onDismissRename = {})
            }
        }
        rule.onNodeWithText("No sessions on the computer right now.").assertIsDisplayed()
        rule.onNodeWithTag("mon-rename-session").assertDoesNotExist()
    }

    @Test
    fun timelineTogglesBarsAndHidesWhenEmpty() {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SubagentTimelineStrip(scenarioSnapshot(), "t-a", NOW, live = false)
            }
        }
        rule.onNodeWithText("Sub-agents over time (2)").assertIsDisplayed()
        rule.onNodeWithTag("timeline-bars").assertDoesNotExist()
        rule.onNodeWithTag("timeline-toggle").performClick()
        rule.onNodeWithTag("timeline-bars").assertIsDisplayed()
        rule.onNodeWithText("Đọc token themes.css", substring = true).assertIsDisplayed()
        rule.onNodeWithTag("timeline-toggle").performClick()
        rule.onNodeWithTag("timeline-bars").assertDoesNotExist()
    }

    @Test
    fun timelineIsAbsentWithoutBarsOrTerminal() {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SubagentTimelineStrip(scenarioSnapshot(), "t-d", NOW, live = false)
                SubagentTimelineStrip(scenarioSnapshot(), null, NOW, live = false)
            }
        }
        rule.onNodeWithTag("timeline-toggle").assertDoesNotExist()
    }
}
