package dev.ccm.orrery.remote.feature.viewers.domain

import dev.ccm.orrery.remote.feature.viewers.arr
import dev.ccm.orrery.remote.feature.viewers.dirJson
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.statusJson
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ViewerModelsTest {
    @Test
    fun dirEntriesSortDirectoriesFirstThenByNameIgnoringCase() {
        val rows = DirEntry.parseAll(
            arr(dirJson("b.txt", "/r/b.txt", false), dirJson("Zeta", "/r/Zeta", true), dirJson("alpha", "/r/alpha", true), dirJson("A.txt", "/r/A.txt", false)),
        )
        assertEquals(listOf("alpha", "Zeta", "A.txt", "b.txt"), rows.map { it.name })
    }

    @Test
    fun dirEntriesSkipRowsWithoutNameOrPath() {
        val rows = DirEntry.parseAll(arr(buildJsonObject { put("name", "x") }, dirJson("ok", "/r/ok", false), JsonPrimitive(3)))
        assertEquals(listOf("ok"), rows.map { it.name })
        assertTrue(DirEntry.parseAll(null).isEmpty())
    }

    @Test
    fun outOfRootFlagParses() {
        assertTrue(DirEntry.parseAll(arr(dirJson("l", "/x/l", false, out = true))).single().outOfRoot)
    }

    @Test
    fun fileViewParsesTextAndEditable() {
        val view = FileView.parse(buildJsonObject { put("kind", "text"); put("path", "/a"); put("size", 12); put("mtimeMs", 100); put("text", "hi"); put("lang", "kotlin") })
        assertEquals(FileKind.Text, view.kind)
        assertEquals(12L, view.size)
        assertEquals("kotlin", view.lang)
        assertTrue(view.editable)
        assertFalse(view.copy(invalidUtf8 = true).editable)
        assertFalse(view.copy(kind = FileKind.Binary).editable)
    }

    @Test
    fun fileViewKindDefaultsToMissingAndUnknownIsOther() {
        assertEquals(FileKind.Missing, FileView.parse(buildJsonObject { }).kind)
        assertEquals(FileKind.Other, FileView.parse(buildJsonObject { put("kind", "weird") }).kind)
        assertEquals(FileKind.TooLarge, FileView.parse(buildJsonObject { put("kind", "too-large") }).kind)
    }

    @Test
    fun mtimeKeepsWholeNumbersIntegral() {
        assertEquals("100", mtimeJson(100.0).content)
        assertEquals("1700000000000", mtimeJson(1.7E12).content)
        assertEquals("100.5", mtimeJson(100.5).content)
    }

    @Test
    fun changeEntryMarksAndStages() {
        assertEquals("A", ChangeEntry("a", "added", "A", ".").mark)
        assertEquals("?", ChangeEntry("a", "untracked", "?", "?").mark)
        assertEquals("!", ChangeEntry("a", "conflict", "U", "U").mark)
        assertEquals("M", ChangeEntry("a", "modified", ".", "M").mark)
        val staged = ChangeEntry("a", "modified", "M", ".")
        assertTrue(staged.staged)
        assertFalse(staged.unstaged)
        val untracked = ChangeEntry("a", "untracked", "?", "?")
        assertFalse(untracked.staged)
        assertTrue(untracked.unstaged)
    }

    @Test
    fun changesStatusParsesAndSplitsLists() {
        val status = ChangesStatus.parse(statusJson(entryJson("a.dart", "M", "."), entryJson("b.dart", ".", "M"), entryJson("c.txt", "?", "?", "untracked")))
        assertEquals("main", status.branch)
        assertEquals(listOf("a.dart"), status.staged.map { it.path })
        assertEquals(listOf("b.dart", "c.txt"), status.unstaged.map { it.path })
        assertNull(status.upstream)
    }

    @Test
    fun joinPathKeepsWindowsSeparators() {
        assertEquals("C:\\work\\alpha\\lib\\a.dart", joinPath("C:\\work\\alpha\\", "lib/a.dart"))
        assertEquals("/work/demo/lib/a.dart", joinPath("/work/demo/", "lib/a.dart"))
    }

    @Test
    fun pathHelpers() {
        assertTrue(samePath("C:\\Work\\Alpha\\", "c:/work/alpha"))
        assertEquals("alpha", baseName("C:\\work\\alpha"))
        assertEquals("a.kt", baseName("/x/y/a.kt"))
        assertEquals("a.kt", baseName("a.kt"))
    }

    @Test
    fun sizeTextUnits() {
        assertEquals("512 B", sizeText(512))
        assertEquals("1.5 KB", sizeText(1536))
        assertEquals("2.0 MB", sizeText(2 * 1048576))
    }

    @Test
    fun changedUnderMatchesTypeAndRoot() {
        val event = buildJsonObject { put("t", "fs.changed"); put("root", "C:/work/alpha") }
        assertTrue(changedUnder(event, "fs.changed", "C:\\work\\alpha"))
        assertFalse(changedUnder(event, "git.changed", "C:\\work\\alpha"))
        assertFalse(changedUnder(event, "fs.changed", "C:\\work\\beta"))
        assertTrue(changedUnder(buildJsonObject { put("t", "fs.changed") }, "fs.changed", "x"))
    }

    @Test
    fun fileListParsesTruncation() {
        val list = FileList.parse(buildJsonObject { put("files", arr(JsonPrimitive("a"), JsonPrimitive("b"))); put("truncated", true) })
        assertEquals(listOf("a", "b"), list.files)
        assertTrue(list.truncated)
    }
}
