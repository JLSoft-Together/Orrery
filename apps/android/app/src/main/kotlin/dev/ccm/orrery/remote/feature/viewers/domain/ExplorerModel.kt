package dev.ccm.orrery.remote.feature.viewers.domain

data class ExplorerRow(val entry: DirEntry, val depth: Int)

enum class FileGlyph { Code, Data, Doc, Image, Plain }

private val codeExt = setOf("dart", "kt", "rs", "ts", "js", "py", "java", "swift")
private val dataExt = setOf("json", "yaml", "yml", "toml", "xml")
private val docExt = setOf("md", "txt")
private val imageExt = setOf("png", "jpg", "jpeg", "webp", "svg", "gif")

fun fileGlyph(name: String): FileGlyph {
    val ext = if (name.contains('.')) name.substringAfterLast('.').lowercase() else ""
    return when (ext) {
        in codeExt -> FileGlyph.Code
        in dataExt -> FileGlyph.Data
        in docExt -> FileGlyph.Doc
        in imageExt -> FileGlyph.Image
        else -> FileGlyph.Plain
    }
}

fun visibleRows(children: Map<String, List<DirEntry>>, expanded: Set<String>, dir: String, depth: Int = 0): List<ExplorerRow> {
    val rows = ArrayList<ExplorerRow>()
    collectRows(children, expanded, dir, depth, rows, hashSetOf(dir))
    return rows
}

private fun collectRows(
    children: Map<String, List<DirEntry>>,
    expanded: Set<String>,
    dir: String,
    depth: Int,
    out: MutableList<ExplorerRow>,
    path: MutableSet<String>,
) {
    for (entry in children[dir].orEmpty()) {
        out.add(ExplorerRow(entry, depth))
        if (entry.directory && entry.path in expanded && path.add(entry.path)) {
            collectRows(children, expanded, entry.path, depth + 1, out, path)
            path.remove(entry.path)
        }
    }
}

data class GitMarks(val marks: Map<String, String> = emptyMap(), val dirtyDirs: Set<String> = emptySet()) {
    fun markOf(path: String): String? = marks[normPath(path)]

    fun dirty(path: String): Boolean = normPath(path) in dirtyDirs
}

fun gitMarks(status: ChangesStatus, root: String): GitMarks {
    val marks = HashMap<String, String>()
    val dirs = HashSet<String>()
    val rootKey = normPath(root)
    for (entry in status.entries) {
        val full = normPath(joinPath(status.root, entry.path))
        marks[full] = entry.mark
        var at = full.lastIndexOf('/')
        while (at > rootKey.length) {
            val dir = full.substring(0, at)
            if (!dirs.add(dir)) break
            at = dir.lastIndexOf('/')
        }
    }
    return GitMarks(marks, dirs)
}

data class FileTarget(val rel: String, val name: String, val parent: String?)

fun fileTarget(rel: String): FileTarget {
    val slash = rel.lastIndexOf('/')
    return FileTarget(rel, rel.substring(slash + 1), if (slash > 0) rel.substring(0, slash) else null)
}
