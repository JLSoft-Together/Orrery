package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalColors(foreground: Int, background: Int, cursor: Int) {
    val current: IntArray = IntArray(TextStyle.NUM_INDEXED_COLORS)

    init {
        System.arraycopy(ANSI_16, 0, current, 0, 16)
        val steps = intArrayOf(0, 0x5f, 0x87, 0xaf, 0xd7, 0xff)
        for (i in 0 until 216) {
            val r = steps[i / 36]
            val g = steps[(i / 6) % 6]
            val b = steps[i % 6]
            current[16 + i] = (0xff shl 24) or (r shl 16) or (g shl 8) or b
        }
        for (i in 0 until 24) {
            val v = 8 + i * 10
            current[232 + i] = (0xff shl 24) or (v shl 16) or (v shl 8) or v
        }
        current[TextStyle.COLOR_INDEX_FOREGROUND] = foreground
        current[TextStyle.COLOR_INDEX_BACKGROUND] = background
        current[TextStyle.COLOR_INDEX_CURSOR] = cursor
    }

    fun resolve(color: Int): Int = if (TextStyle.isIndexed(color)) current[color] else color

    companion object {
        val ANSI_16: IntArray = intArrayOf(
            0xff000000.toInt(), 0xffcd0000.toInt(), 0xff00cd00.toInt(), 0xffcdcd00.toInt(),
            0xff6495ed.toInt(), 0xffcd00cd.toInt(), 0xff00cdcd.toInt(), 0xffe5e5e5.toInt(),
            0xff7f7f7f.toInt(), 0xffff0000.toInt(), 0xff00ff00.toInt(), 0xffffff00.toInt(),
            0xff5c5cff.toInt(), 0xffff00ff.toInt(), 0xff00ffff.toInt(), 0xffffffff.toInt(),
        )
    }
}
