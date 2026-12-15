package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.arr
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.dirJson
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.statusJson
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ExplorerViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Probe(val vm: ExplorerViewModel, val source: FakeViewerSource) {
        var ui = ExplorerUi()
        val names get() = ui.rows.map { it.entry.name }
    }

    private fun TestScope.probe(setup: FakeViewerSource.() -> Unit = {}): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val source = FakeViewerSource(backgroundScope)
        source.commands.on("fs.list") { f ->
            val dir = (f!!["dir"] as JsonPrimitive).content
            okReply(
                if (dir == ROOT) {
                    arr(dirJson("lib", "$ROOT\\lib", true), dirJson("main.dart", "$ROOT\\main.dart", false))
                } else {
                    arr(dirJson("a.dart", "$ROOT\\lib\\a.dart", false))
                },
            )
        }
        source.commands.on("git.status") { okReply(statusJson(entryJson("lib/a.dart", ".", "M"), entryJson("main.dart", "?", "?", "untracked"))) }
        source.commands.on("fs.files") {
            okReply(buildJsonObject { put("files", arr(JsonPrimitive("lib/ui/tab_page.dart"), JsonPrimitive("lib/remote/protocol.dart"), JsonPrimitive("test/tab_test.dart"))); put("truncated", false) })
        }
        source.setup()
        val vm = ExplorerViewModel("m", ROOT, source, work = dispatcher)
        val p = Probe(vm, source)
        vm.ui.onEach { p.ui = it }.launchIn(backgroundScope)
        runCurrent()
        return p
    }

    @Test
    fun loadsRootAndWatchesFsAndGit() = runTest {
        val p = probe()
        assertTrue(p.ui.rootLoaded)
        assertEquals(listOf("lib", "main.dart"), p.names)
        assertTrue(p.source.commands.types().containsAll(listOf("fs.watch", "git.watch", "fs.list", "git.status")))
        assertTrue(p.ui.busy.isEmpty())
    }

    @Test
    fun marksFilesAndDirtyDirectories() = runTest {
        val p = probe()
        assertEquals("?", p.ui.marks.markOf("$ROOT\\main.dart"))
        assertTrue(p.ui.marks.dirty("$ROOT\\lib"))
        assertEquals("M", p.ui.marks.markOf("$ROOT\\lib\\a.dart"))
    }

    @Test
    fun statusFailureClearsMarks() = runTest {
        val p = probe { commands.on("git.status") { cmdFail("denied") } }
        assertTrue(p.ui.marks.marks.isEmpty())
        assertTrue(p.ui.rootLoaded)
    }

    @Test
    fun expandingLoadsChildrenOnceAndCollapseKeepsThem() = runTest {
        val p = probe()
        val lib = p.ui.rows.first { it.entry.name == "lib" }.entry
        assertFalse(p.names.contains("a.dart"))
        p.vm.toggle(lib)
        runCurrent()
        assertEquals(listOf("lib", "a.dart", "main.dart"), p.names)
        assertEquals(1, p.ui.rows[1].depth)
        p.vm.toggle(lib)
        runCurrent()
        assertEquals(listOf("lib", "main.dart"), p.names)
        p.vm.toggle(lib)
        runCurrent()
        assertEquals(listOf("lib", "a.dart", "main.dart"), p.names)
        assertEquals(2, p.source.commands.count("fs.list"))
    }

    @Test
    fun rootFailureShowsErrorThenRetryRecovers() = runTest {
        var fail = true
        val p = probe { commands.on("fs.list") { if (fail) cmdFail("timeout") else okReply(arr(dirJson("x", "$ROOT\\x", false))) } }
        assertFalse(p.ui.rootLoaded)
        assertNotNull(p.ui.rootError)
        fail = false
        p.vm.retryRoot()
        runCurrent()
        assertTrue(p.ui.rootLoaded)
        assertNull(p.ui.rootError)
        assertEquals(listOf("x"), p.names)
    }

    @Test
    fun searchLoadsFileListOnceAndRanksByFuzzy() = runTest {
        val p = probe()
        assertEquals(0, p.source.commands.count("fs.files"))
        p.vm.startSearch()
        runCurrent()
        assertEquals(1, p.source.commands.count("fs.files"))
        p.vm.setQuery("tabpage")
        runCurrent()
        assertEquals("lib/ui/tab_page.dart", p.ui.hits.first())
        p.vm.setQuery("zzz")
        runCurrent()
        assertTrue(p.ui.hits.isEmpty())
        p.vm.stopSearch()
        runCurrent()
        assertFalse(p.ui.searching)
        assertEquals("", p.ui.query)
        p.vm.startSearch()
        runCurrent()
        assertEquals(1, p.source.commands.count("fs.files"))
    }

    @Test
    fun filesFailureSurfacesErrorStateForRetry() = runTest {
        val p = probe { commands.on("fs.files") { cmdFail("timeout") } }
        p.vm.startSearch()
        runCurrent()
        assertNotNull(p.vm.files.state.value.error)
        assertFalse(p.vm.files.state.value.has)
    }

    @Test
    fun fsChangedRefreshesAfterDebounceAndRefetchesFilesWhenSearching() = runTest {
        val p = probe()
        p.vm.startSearch()
        runCurrent()
        val lists = p.source.commands.count("fs.list")
        p.source.bus.emit(buildJsonObject { put("t", "fs.changed"); put("root", ROOT) })
        p.source.bus.emit(buildJsonObject { put("t", "git.changed"); put("root", ROOT) })
        runCurrent()
        advanceTimeBy(399)
        assertEquals(lists, p.source.commands.count("fs.list"))
        advanceTimeBy(2)
        runCurrent()
        assertEquals(lists + 1, p.source.commands.count("fs.list"))
        assertEquals(2, p.source.commands.count("fs.files"))
        assertEquals(2, p.source.commands.count("git.status"))
    }

    @Test
    fun eventsForOtherRootsAreIgnored() = runTest {
        val p = probe()
        val before = p.source.commands.calls.size
        p.source.bus.emit(buildJsonObject { put("t", "fs.changed"); put("root", "C:\\work\\beta") })
        runCurrent()
        advanceTimeBy(1_000)
        assertEquals(before, p.source.commands.calls.size)
    }

    @Test
    fun pullRefreshReloadsExpandedDirectoriesAndClearsFlag() = runTest {
        val p = probe()
        p.vm.toggle(p.ui.rows.first().entry)
        runCurrent()
        p.vm.pullRefresh()
        runCurrent()
        assertFalse(p.ui.refreshing)
        assertEquals(4, p.source.commands.count("fs.list"))
    }

    @Test
    fun clearingUnwatchesBoth() = runTest {
        val p = probe()
        p.vm.onCleared()
        runCurrent()
        assertTrue(p.source.commands.types().containsAll(listOf("fs.unwatch", "git.unwatch")))
    }
}
