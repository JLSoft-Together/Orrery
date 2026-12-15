package dev.ccm.orrery.remote.feature.terminal.engine

object WcWidth {
    private val bmp: ByteArray = ByteArray(0x10000).also { table ->
        for (c in 0 until 0x10000) table[c] = compute(c).toByte()
    }

    fun width(ucs: Int): Int = if (ucs in 0..0xffff) bmp[ucs].toInt() else compute(ucs)

    fun width(chars: CharArray, index: Int): Int {
        val c = chars[index]
        return if (Character.isHighSurrogate(c)) width(Character.toCodePoint(c, chars[index + 1])) else width(c.code)
    }

    fun zeroWidthCharsCount(chars: CharArray, start: Int, end: Int): Int {
        if (start < 0 || start >= chars.size) return 0
        var count = 0
        var i = start
        while (i < end && i < chars.size) {
            if (Character.isHighSurrogate(chars[i])) {
                if (width(Character.toCodePoint(chars[i], chars[i + 1])) <= 0) count++
                i += 2
            } else {
                if (width(chars[i].code) <= 0) count++
                i++
            }
        }
        return count
    }

    private fun compute(ucs: Int): Int {
        if (ucs == 0 || ucs == 0x034F || ucs in 0x200B..0x200F || ucs == 0x2028 || ucs == 0x2029 ||
            ucs in 0x202A..0x202E || ucs in 0x2060..0x2063
        ) return 0
        if (ucs < 32 || ucs in 0x07F until 0x0A0) return 0
        if (inTable(WcWidthTables.ZERO_WIDTH, ucs)) return 0
        return if (inTable(WcWidthTables.WIDE_EASTASIAN, ucs)) 2 else 1
    }

    private fun inTable(table: IntArray, c: Int): Boolean {
        if (c < table[0]) return false
        var bot = 0
        var top = table.size / 2 - 1
        while (top >= bot) {
            val mid = (bot + top) ushr 1
            when {
                table[mid * 2 + 1] < c -> bot = mid + 1
                table[mid * 2] > c -> top = mid - 1
                else -> return true
            }
        }
        return false
    }
}
