package dev.ccm.orrery.remote.feature.terminal.engine

object TextStyle {
    const val BOLD = 1
    const val ITALIC = 1 shl 1
    const val UNDERLINE = 1 shl 2
    const val BLINK = 1 shl 3
    const val INVERSE = 1 shl 4
    const val INVISIBLE = 1 shl 5
    const val STRIKETHROUGH = 1 shl 6
    const val PROTECTED = 1 shl 7
    const val DIM = 1 shl 8
    private const val TRUECOLOR_FG = 1 shl 9
    private const val TRUECOLOR_BG = 1 shl 10

    const val COLOR_INDEX_FOREGROUND = 256
    const val COLOR_INDEX_BACKGROUND = 257
    const val COLOR_INDEX_CURSOR = 258
    const val NUM_INDEXED_COLORS = 259

    val NORMAL: Long = encode(COLOR_INDEX_FOREGROUND, COLOR_INDEX_BACKGROUND, 0)

    fun encode(foreColor: Int, backColor: Int, effect: Int): Long {
        var result = (effect and 0x1ff).toLong()
        result = if ((foreColor.toLong() and 0xff000000L) == 0xff000000L) {
            result or TRUECOLOR_FG.toLong() or ((foreColor.toLong() and 0x00ffffffL) shl 40)
        } else {
            result or ((foreColor.toLong() and 0x1ffL) shl 40)
        }
        result = if ((backColor.toLong() and 0xff000000L) == 0xff000000L) {
            result or TRUECOLOR_BG.toLong() or ((backColor.toLong() and 0x00ffffffL) shl 16)
        } else {
            result or ((backColor.toLong() and 0x1ffL) shl 16)
        }
        return result
    }

    fun foreColor(style: Long): Int =
        if (style and TRUECOLOR_FG.toLong() == 0L) ((style ushr 40) and 0x1ffL).toInt()
        else (0xff000000L or ((style ushr 40) and 0x00ffffffL)).toInt()

    fun backColor(style: Long): Int =
        if (style and TRUECOLOR_BG.toLong() == 0L) ((style ushr 16) and 0x1ffL).toInt()
        else (0xff000000L or ((style ushr 16) and 0x00ffffffL)).toInt()

    fun effect(style: Long): Int = (style and 0x7ffL).toInt()

    fun isIndexed(color: Int): Boolean = (color.toLong() and 0xff000000L) != 0xff000000L
}
