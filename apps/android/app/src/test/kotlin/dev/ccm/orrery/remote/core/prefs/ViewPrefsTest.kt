package dev.ccm.orrery.remote.core.prefs

import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

@OptIn(ExperimentalCoroutinesApi::class)
class ViewPrefsTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun roundTripsThroughJson() {
        val prefs = ViewPrefs(monitor = ViewMode.Alternate, workspace = ViewMode.Alternate)
        val back = ViewPrefs.fromJson(prefs.toJson())
        assertEquals(ViewMode.Alternate, back.monitor)
        assertEquals(ViewMode.Alternate, back.workspace)
        assertEquals(ViewMode.Primary, ViewPrefs.fromJson(JsonPrimitive("junk")).monitor)
        assertEquals(ViewPrefs(), ViewPrefs.fromJson(JsonNull))
    }

    @Test
    fun followDesktopDefaultsOffAndRoundTrips() {
        assertFalse(ViewPrefs().followDesktop)
        assertFalse(ViewPrefs.fromJson(null).followDesktop)
        assertFalse(ViewPrefs.fromJson(Json.parseToJsonElement("""{"theme":"auto"}""")).followDesktop)
        val on = ViewPrefs().copy(followDesktop = true)
        assertTrue(ViewPrefs.fromJson(on.toJson()).followDesktop)
    }

    @Test
    fun unknownLanguageAndThemeFallBackToAuto() {
        val p = ViewPrefs.fromJson(Json.parseToJsonElement("""{"language":"fr","theme":"neon"}"""))
        assertEquals("auto", p.language)
        assertEquals("auto", p.theme)
        val ok = ViewPrefs.fromJson(Json.parseToJsonElement("""{"language":"vi","theme":"dark"}"""))
        assertEquals("vi", ok.language)
        assertEquals("dark", ok.theme)
    }

    @Test
    fun readsTheFlutterFileFormat() = runTest {
        val dir = folder.newFolder()
        File(dir, FileViewPrefsStore.FILE).writeText("""{"monitor":"alternate","workspace":"primary","language":"vi","theme":"dark","followDesktop":true}""")
        val loaded = FileViewPrefsStore(dir, Dispatchers.Unconfined).load()
        assertEquals(ViewMode.Alternate, loaded.monitor)
        assertEquals("vi", loaded.language)
        assertTrue(loaded.followDesktop)
    }

    @Test
    fun missingOrBrokenFileGivesDefaults() = runTest {
        val dir = folder.newFolder()
        val store = FileViewPrefsStore(dir, Dispatchers.Unconfined)
        assertEquals(ViewPrefs(), store.load())
        File(dir, FileViewPrefsStore.FILE).writeText("{not json")
        assertEquals(ViewPrefs(), store.load())
    }

    @Test
    fun saveThenLoad() = runTest {
        val dir = folder.newFolder()
        val store = FileViewPrefsStore(dir, Dispatchers.Unconfined)
        store.save(ViewPrefs(monitor = ViewMode.Alternate, language = "en"))
        val back = store.load()
        assertEquals(ViewMode.Alternate, back.monitor)
        assertEquals("en", back.language)
    }

    private class MemoryStore(var value: ViewPrefs = ViewPrefs()) : ViewPrefsStore {
        val saved = mutableListOf<ViewPrefs>()

        override suspend fun load(): ViewPrefs = value

        override suspend fun save(prefs: ViewPrefs) {
            saved.add(prefs)
            value = prefs
        }
    }

    @Test
    fun repositoryAppliesSavedValueThenPersistsToggles() {
        val store = MemoryStore(ViewPrefs(monitor = ViewMode.Alternate))
        val scope = TestScope(UnconfinedTestDispatcher())
        val repo = ViewPrefsRepository(store, scope.backgroundScope)
        scope.testScheduler.advanceUntilIdle()
        assertEquals(ViewMode.Alternate, repo.prefs.value.monitor)
        repo.toggleMonitor()
        scope.testScheduler.advanceUntilIdle()
        assertEquals(ViewMode.Primary, repo.prefs.value.monitor)
        assertEquals(ViewMode.Primary, store.saved.last().monitor)
    }

    @Test
    fun touchedBeforeLoadWinsOverLoadedValue() {
        val gate = kotlinx.coroutines.CompletableDeferred<Unit>()
        val store = object : ViewPrefsStore {
            override suspend fun load(): ViewPrefs {
                gate.await()
                return ViewPrefs(monitor = ViewMode.Alternate)
            }

            override suspend fun save(prefs: ViewPrefs) = Unit
        }
        val scope = TestScope(UnconfinedTestDispatcher())
        val repo = ViewPrefsRepository(store, scope.backgroundScope)
        repo.toggleWorkspace()
        gate.complete(Unit)
        scope.testScheduler.advanceUntilIdle()
        assertEquals(ViewMode.Primary, repo.prefs.value.monitor)
        assertEquals(ViewMode.Alternate, repo.prefs.value.workspace)
    }
}
