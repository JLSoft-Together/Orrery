package dev.ccm.orrery.remote.feature.viewers.domain.diff

enum class DiffKind { Add, Del, Ctx, Hunk }

data class DiffLine(val kind: DiffKind, val text: String, val oldNo: Int?, val newNo: Int?)

private val HUNK_HEADER = Regex("""^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@""")

fun parseDiff(text: String): List<DiffLine> {
    val lines = ArrayList<DiffLine>()
    var oldNo = 0
    var newNo = 0
    var inHunk = false
    val source = if (text.endsWith("\n")) text.substring(0, text.length - 1) else text
    for (raw in source.split('\n')) {
        val line = if (raw.endsWith("\r")) raw.substring(0, raw.length - 1) else raw
        val match = HUNK_HEADER.find(line)
        if (match != null) {
            oldNo = match.groupValues[1].toInt()
            newNo = match.groupValues[2].toInt()
            inHunk = true
            lines += DiffLine(DiffKind.Hunk, line, null, null)
            continue
        }
        if (!inHunk || line.startsWith("\\")) continue
        if (line.startsWith("+")) {
            lines += DiffLine(DiffKind.Add, line.substring(1), null, newNo++)
        } else if (line.startsWith("-")) {
            lines += DiffLine(DiffKind.Del, line.substring(1), oldNo++, null)
        } else if (line.isNotEmpty() || oldNo > 0) {
            val body = if (line.isEmpty()) "" else line.substring(1)
            lines += DiffLine(DiffKind.Ctx, body, oldNo++, newNo++)
        }
    }
    return lines
}

sealed interface DiffRow {
    data class Line(val line: DiffLine) : DiffRow

    data class HunkFold(val start: Int, val count: Int) : DiffRow

    data class Fold(val start: Int, val count: Int) : DiffRow
}

const val FOLD_ABOVE = 12
const val FOLD_KEEP = 3
const val HUNK_FOLD_ABOVE = 80

fun foldRows(lines: List<DiffLine>, open: Set<Int>): List<DiffRow> {
    val rows = ArrayList<DiffRow>()
    var i = 0
    while (i < lines.size) {
        if (lines[i].kind != DiffKind.Ctx) {
            rows += DiffRow.Line(lines[i])
            i++
            continue
        }
        var j = i
        while (j < lines.size && lines[j].kind == DiffKind.Ctx) j++
        val run = j - i
        if (run > FOLD_ABOVE && i !in open) {
            val leading = i == 0 || lines[i - 1].kind == DiffKind.Hunk
            val trailing = j == lines.size
            val head = if (leading) 0 else FOLD_KEEP
            val tail = if (trailing) 0 else FOLD_KEEP
            if (run - head - tail > 4) {
                for (k in i until i + head) rows += DiffRow.Line(lines[k])
                rows += DiffRow.Fold(i, run - head - tail)
                for (k in j - tail until j) rows += DiffRow.Line(lines[k])
                i = j
                continue
            }
        }
        for (k in i until j) rows += DiffRow.Line(lines[k])
        i = j
    }
    return rows
}

data class LineRef(val old: Boolean, val no: Int) {
    val key: String
        get() = "${if (old) 'o' else 'n'}$no"
}

fun lineRef(line: DiffLine): LineRef? = when (line.kind) {
    DiffKind.Hunk -> null
    DiffKind.Del -> line.oldNo?.let { LineRef(true, it) }
    else -> line.newNo?.let { LineRef(false, it) }
}

fun rowsFor(lines: List<DiffLine>, openCtx: Set<Int>, openHunks: Set<Int>, hunkLimit: Int = HUNK_FOLD_ABOVE): List<DiffRow> {
    val rows = ArrayList<DiffRow>(lines.size)
    var i = 0
    while (i < lines.size) {
        if (lines[i].kind == DiffKind.Hunk) {
            rows += DiffRow.Line(lines[i])
            i++
        }
        var j = i
        while (j < lines.size && lines[j].kind != DiffKind.Hunk) j++
        val body = j - i
        if (body > hunkLimit && i !in openHunks) {
            rows += DiffRow.HunkFold(i, body)
        } else if (body > 0) {
            val local = HashSet<Int>()
            for (o in openCtx) if (o in i until j) local += o - i
            for (row in foldRows(lines.subList(i, j), local)) {
                rows += if (row is DiffRow.Fold) DiffRow.Fold(row.start + i, row.count) else row
            }
        }
        i = j
    }
    return rows
}

data class DiffStats(val added: Int, val removed: Int)

fun diffStats(lines: List<DiffLine>): DiffStats = DiffStats(lines.count { it.kind == DiffKind.Add }, lines.count { it.kind == DiffKind.Del })
