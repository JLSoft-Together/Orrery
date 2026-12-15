package dev.ccm.orrery.remote.feature.terminal.engine

interface RowCells {
    val text: CharArray
    val spaceUsed: Int
    val styles: LongArray
    val lineWrap: Boolean
    val version: Int
}

class FrozenRow private constructor(
    override val text: CharArray,
    override val spaceUsed: Int,
    override val styles: LongArray,
    override val lineWrap: Boolean,
    override val version: Int,
) : RowCells {
    fun plainText(): String {
        var end = spaceUsed
        while (end > 0 && text[end - 1] == ' ') end--
        return String(text, 0, end)
    }

    companion object {
        fun of(row: RowCells): FrozenRow =
            FrozenRow(row.text.copyOf(row.spaceUsed), row.spaceUsed, row.styles.copyOf(), row.lineWrap, row.version)
    }
}
