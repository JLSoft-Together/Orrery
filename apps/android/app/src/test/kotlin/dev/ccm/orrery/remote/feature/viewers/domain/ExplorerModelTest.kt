package dev.ccm.orrery.remote.feature.viewers.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ExplorerModelTest {
    private val root = "/w/r"

    private fun dir(name: String, parent: String = root) = DirEntry(name, "$parent/$name", true, false)

    private fun file(name: String, parent: String = root) = DirEntry(name, "$parent/$name", false, false)

    @Test
    fun visibleRowsNestExpandedDirectoriesOnly() {
        val children = mapOf(root to listOf(dir("lib"), file("main.kt")), "$root/lib" to listOf(file("a.kt"), dir("sub", "$root/lib")), "$root/lib/sub" to listOf(file("deep.kt", "$root/lib/sub")))
        assertEquals(listOf("lib", "main.kt"), visibleRows(children, emptySet(), root).map { it.entry.name })
        val open = visibleRows(children, setOf("$root/lib"), root)
        assertEquals(listOf("lib" to 0, "a.kt" to 1, "sub" to 1, "main.kt" to 0), open.map { it.entry.name to it.depth })
        val deep = visibleRows(children, setOf("$root/lib", "$root/lib/sub"), root)
        assertEquals(listOf("lib", "a.kt", "sub", "deep.kt", "main.kt"), deep.map { it.entry.name })
        assertEquals(2, deep[3].depth)
    }

    @Test
    fun cyclicListingDoesNotRecurseForever() {
        val children = mapOf(root to listOf(dir("lib")), "$root/lib" to listOf(dir("lib")))
        val rows = visibleRows(children, setOf("$root/lib"), root)
        assertEquals(listOf("lib" to 0, "lib" to 1), rows.map { it.entry.name to it.depth })
    }

    @Test
    fun unloadedExpandedDirectoryShowsNothingUnderIt() {
        val children = mapOf(root to listOf(dir("lib")))
        assertEquals(1, visibleRows(children, setOf("$root/lib"), root).size)
    }

    @Test
    fun gitMarksMapFilesAndDirtyParents() {
        val status = ChangesStatus(
            "C:\\work\\alpha",
            listOf(ChangeEntry("lib/a.dart", "modified", ".", "M"), ChangeEntry("main.dart", "untracked", "?", "?"), ChangeEntry("lib/deep/x.dart", "deleted", ".", "D")),
        )
        val marks = gitMarks(status, "C:\\work\\alpha")
        assertEquals("M", marks.markOf("C:\\work\\alpha\\lib\\a.dart"))
        assertEquals("?", marks.markOf("C:\\work\\alpha\\main.dart"))
        assertEquals("D", marks.markOf("c:/work/alpha/lib/deep/x.dart"))
        assertTrue(marks.dirty("C:\\work\\alpha\\lib"))
        assertTrue(marks.dirty("C:\\work\\alpha\\lib\\deep"))
        assertFalse(marks.dirty("C:\\work\\alpha"))
        assertNull(marks.markOf("C:\\work\\alpha\\other.dart"))
    }

    @Test
    fun fileGlyphByExtension() {
        assertEquals(FileGlyph.Code, fileGlyph("a.KT"))
        assertEquals(FileGlyph.Data, fileGlyph("pubspec.yaml"))
        assertEquals(FileGlyph.Doc, fileGlyph("README.md"))
        assertEquals(FileGlyph.Image, fileGlyph("logo.webp"))
        assertEquals(FileGlyph.Plain, fileGlyph("Makefile"))
    }

    @Test
    fun fileTargetSplitsNameAndParent() {
        val t = fileTarget("lib/ui/a.dart")
        assertEquals("a.dart", t.name)
        assertEquals("lib/ui", t.parent)
        assertNull(fileTarget("a.dart").parent)
    }

    @Test
    fun viewerToolsHideMissingCapsAndUnrouted() {
        val routed = setOf(ViewerTool.Explorer, ViewerTool.Checklist, ViewerTool.TestDev)
        assertEquals(listOf(ViewerTool.Explorer), viewerTools({ false }, routed))
        assertEquals(listOf(ViewerTool.Explorer, ViewerTool.Checklist), viewerTools({ it == "checklist" }, routed))
        assertEquals(listOf(ViewerTool.Explorer, ViewerTool.TestDev), viewerTools({ it == "qadev" }, routed))
    }
}
