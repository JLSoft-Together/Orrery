package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.confirmReply
import dev.ccm.orrery.remote.feature.viewers.dataFail
import dev.ccm.orrery.remote.feature.viewers.domain.FileKind
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.fileJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.remote.store.MachineView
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
import kotlinx.serialization.json.buildJsonArray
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
class FileViewModelTest {
    private val path = "$ROOT\\main.dart"

    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Probe(val vm: FileViewModel, val source: FakeViewerSource) {
        var ui = FileUi()
        val toasts = mutableListOf<UiText>()
    }

    private fun TestScope.probe(text: String = "one\ntwo\n", line: Int? = null, setup: FakeViewerSource.() -> Unit = {}): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val source = FakeViewerSource(backgroundScope)
        source.commands.on("fs.read") { okReply(fileJson(text)) }
        source.commands.on("fs.write") { f -> okReply(buildJsonObject { put("ok", true); put("path", path); put("mtimeMs", 200); put("size", 5) }) }
        source.setup()
        val vm = FileViewModel("m", ROOT, path, line, source, work = dispatcher, now = { testScheduler.currentTime })
        val p = Probe(vm, source)
        vm.ui.onEach { p.ui = it }.launchIn(backgroundScope)
        vm.toasts.onEach { p.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return p
    }

    private fun changed(p: Probe, vararg paths: String) = p.source.bus.tryEmit(
        buildJsonObject { put("t", "fs.changed"); put("root", ROOT); put("paths", buildJsonArray { paths.forEach { add(JsonPrimitive(it)) } }) },
    )

    @Test
    fun loadsHighlightsAndWatches() = runTest {
        val p = probe()
        assertEquals(FileKind.Text, p.ui.file!!.kind)
        assertEquals(3, p.ui.code.size)
        assertFalse(p.ui.loading)
        assertNull(p.ui.error)
        assertTrue(p.source.commands.types().containsAll(listOf("fs.watch", "fs.read")))
        assertEquals(path, (p.source.commands.fieldsOf("fs.read")!!["path"] as JsonPrimitive).content)
    }

    @Test
    fun tooLargeFileHasNoCodeAndIsNotEditable() = runTest {
        val p = probe { commands.on("fs.read") { okReply(buildJsonObject { put("kind", "too-large"); put("path", "x"); put("size", 3_000_000); put("mtimeMs", 1) }) } }
        assertEquals(FileKind.TooLarge, p.ui.file!!.kind)
        assertEquals(0, p.ui.code.size)
        assertFalse(p.ui.file!!.editable)
    }

    @Test
    fun loadFailureShowsErrorAndRetryReloads() = runTest {
        var fail = true
        val p = probe { commands.on("fs.read") { if (fail) cmdFail("limit") else okReply(fileJson("x")) } }
        assertNull(p.ui.file)
        assertEquals("limit", (p.ui.error as ViewerFailure).code)
        fail = false
        p.vm.load()
        runCurrent()
        assertNotNull(p.ui.file)
        assertNull(p.ui.error)
    }

    @Test
    fun editSavesWithBaseAndTextThenLeavesEditMode() = runTest {
        val p = probe()
        p.vm.startEdit()
        runCurrent()
        assertTrue(p.ui.editing)
        assertEquals("one\ntwo\n", p.vm.editText)
        assertFalse(p.vm.dirty)
        p.vm.edit("changed")
        assertTrue(p.vm.dirty)
        p.vm.save()
        runCurrent()
        val fields = p.source.commands.fieldsOf("fs.write")!!
        assertEquals("100", (fields["base"] as JsonPrimitive).content)
        assertEquals("changed", (fields["text"] as JsonPrimitive).content)
        assertEquals(path, (fields["path"] as JsonPrimitive).content)
        assertFalse(p.ui.editing)
        assertFalse(p.ui.saving)
        assertEquals("changed", p.ui.file!!.text)
        assertEquals(200.0, p.ui.file!!.mtimeMs, 0.0)
        assertEquals(UiText.Res(R.string.v_saved), p.toasts.last())
        assertFalse(p.vm.dirty)
    }

    @Test
    fun secondSaveUsesTheNewBase() = runTest {
        val p = probe()
        p.vm.startEdit(); runCurrent(); p.vm.edit("a"); p.vm.save(); runCurrent()
        p.vm.startEdit(); runCurrent(); p.vm.edit("b"); p.vm.save(); runCurrent()
        val writes = p.source.commands.calls.filter { it.first == "fs.write" }
        assertEquals(listOf("100", "200"), writes.map { (it.second!!["base"] as JsonPrimitive).content })
    }

    @Test
    fun conflictKeepsEditAndShowsBanner() = runTest {
        val p = probe { commands.on("fs.write") { dataFail("conflict") } }
        p.vm.startEdit()
        runCurrent()
        p.vm.edit("mine")
        p.vm.save()
        runCurrent()
        assertTrue(p.ui.editing)
        assertTrue(p.ui.diskChanged)
        assertFalse(p.ui.saving)
        assertEquals("mine", p.vm.editText)
        assertEquals(UiText.Res(R.string.v_err_conflict), p.toasts.last())
    }

    @Test
    fun pendingConfirmToastsAndStaysInEditMode() = runTest {
        val p = probe { commands.on("fs.write") { confirmReply() } }
        p.vm.startEdit()
        runCurrent()
        p.vm.edit("mine")
        p.vm.save()
        runCurrent()
        assertTrue(p.ui.editing)
        assertFalse(p.ui.saving)
        assertEquals(UiText.Res(R.string.v_wait_confirm), p.toasts.last())
    }

    @Test
    fun otherFailureToastsAndKeepsEditing() = runTest {
        val p = probe { commands.on("fs.write") { cmdFail("timeout") } }
        p.vm.startEdit(); runCurrent(); p.vm.edit("x"); p.vm.save(); runCurrent()
        assertTrue(p.ui.editing)
        assertFalse(p.ui.diskChanged)
        assertEquals(UiText.Res(R.string.err_timeout), p.toasts.last())
    }

    @Test
    fun diskChangeWhileEditingShowsBannerWithoutReload() = runTest {
        val p = probe()
        p.vm.startEdit()
        runCurrent()
        changed(p, path)
        runCurrent()
        advanceTimeBy(1_000)
        assertTrue(p.ui.diskChanged)
        assertEquals(1, p.source.commands.count("fs.read"))
    }

    @Test
    fun changeRightAfterOwnSaveIsNotAConflict() = runTest {
        val p = probe()
        p.vm.startEdit(); runCurrent(); p.vm.edit("a"); p.vm.save(); runCurrent()
        p.vm.startEdit()
        runCurrent()
        changed(p, path)
        runCurrent()
        assertFalse(p.ui.diskChanged)
        advanceTimeBy(3_500)
        changed(p, path)
        runCurrent()
        assertTrue(p.ui.diskChanged)
    }

    @Test
    fun changeWhileReadingReloadsAfterDebounce() = runTest {
        val p = probe()
        changed(p, "C:/WORK/alpha/main.dart")
        runCurrent()
        advanceTimeBy(349)
        assertEquals(1, p.source.commands.count("fs.read"))
        advanceTimeBy(2)
        runCurrent()
        assertEquals(2, p.source.commands.count("fs.read"))
    }

    @Test
    fun changeToAnotherPathIsIgnored() = runTest {
        val p = probe()
        changed(p, "$ROOT\\other.dart")
        runCurrent()
        advanceTimeBy(1_000)
        assertEquals(1, p.source.commands.count("fs.read"))
    }

    @Test
    fun viewRoleCannotEditOrSave() = runTest {
        val p = probe { view.value = MachineView(hello = roleHello("view")) }
        p.vm.startEdit()
        runCurrent()
        assertFalse(p.ui.editing)
        assertEquals(UiText.Res(R.string.role_need_full), p.toasts.last())
        assertFalse(p.ui.full)
        p.vm.save()
        assertEquals(0, p.source.commands.count("fs.write"))
    }

    @Test
    fun chatRoleIsStillReadOnly() = runTest {
        val p = probe { view.value = MachineView(hello = roleHello("chat")) }
        p.vm.startEdit()
        runCurrent()
        assertFalse(p.ui.editing)
    }

    @Test
    fun roleChangeToFullEnablesEdit() = runTest {
        val p = probe { view.value = MachineView(hello = roleHello("view")) }
        assertFalse(p.ui.full)
        p.source.view.value = MachineView(hello = roleHello("full"))
        runCurrent()
        assertTrue(p.ui.full)
        p.vm.startEdit()
        runCurrent()
        assertTrue(p.ui.editing)
    }

    @Test
    fun reloadWhileEditingLeavesEditMode() = runTest {
        val p = probe()
        p.vm.startEdit()
        runCurrent()
        p.vm.load()
        runCurrent()
        assertFalse(p.ui.editing)
        assertFalse(p.ui.diskChanged)
    }

    @Test
    fun invalidUtf8FileCannotBeEdited() = runTest {
        val p = probe { commands.on("fs.read") { okReply(buildJsonObject { put("kind", "text"); put("path", "x"); put("size", 1); put("mtimeMs", 1); put("text", "x"); put("invalidUtf8", true) }) } }
        p.vm.startEdit()
        runCurrent()
        assertFalse(p.ui.editing)
    }

    @Test
    fun initialLineIsKept() = runTest {
        assertEquals(42, probe(line = 42).vm.line)
    }

    @Test
    fun clearingUnwatches() = runTest {
        val p = probe()
        p.vm.onCleared()
        runCurrent()
        assertTrue("fs.unwatch" in p.source.commands.types())
    }

}
