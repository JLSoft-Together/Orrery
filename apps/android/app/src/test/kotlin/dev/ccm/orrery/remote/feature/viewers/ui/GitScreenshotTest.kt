package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogScreen
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.resetMain
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
abstract class GitShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = GitHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        h.scheduler.runCurrent()
        rule.mainClock.advanceTimeBy(500)
        h.scheduler.runCurrent()
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/git_${name}_${mode}_$suffix.png")
    }

    protected fun log(dark: Boolean) {
        val vm = h.log()
        shoot("log", dark) { LogScreen(vm, onBack = {}, onOpenCommit = {}, onOpenBranches = {}) }
    }

    protected fun commit(dark: Boolean) {
        val vm = h.commit()
        shoot("commit", dark) { CommitScreen(vm, onBack = {}, onOpenFile = {}) }
    }

    protected fun branches(dark: Boolean) {
        val vm = h.branches()
        shoot("branches", dark) { BranchesScreen(vm, onBack = {}) }
    }

    protected fun changes(dark: Boolean) {
        val vm = h.changes()
        val review = h.review()
        shoot("changes", dark) { ChangesScreen(vm, review, onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}, onOpenLog = {}) }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class GitShotsEnTest : GitShots("en") {
    @Test fun logLight() = log(false)

    @Test fun logDark() = log(true)

    @Test fun commitLight() = commit(false)

    @Test fun commitDark() = commit(true)

    @Test fun branchesLight() = branches(false)

    @Test fun branchesDark() = branches(true)

    @Test fun changesLight() = changes(false)

    @Test fun changesDark() = changes(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class GitShotsViTest : GitShots("vi") {
    @Test fun logLight() = log(false)

    @Test fun commitLight() = commit(false)

    @Test fun branchesLight() = branches(false)

    @Test fun changesLight() = changes(false)
}
