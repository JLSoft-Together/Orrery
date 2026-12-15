package dev.ccm.orrery.remote.feature.terminal.engine

internal fun TerminalEmulator.selectGraphicRendition() {
    if (argIndex >= args.size) argIndex = args.size - 1
    var i = 0
    while (i <= argIndex) {
        if (argsSubParams and (1 shl i) != 0) {
            i++
            continue
        }
        var code = getArg(i, 0, false)
        if (code < 0) {
            if (argIndex > 0) {
                i++
                continue
            }
            code = 0
        }
        when (code) {
            0 -> {
                foreColor = TextStyle.COLOR_INDEX_FOREGROUND
                backColor = TextStyle.COLOR_INDEX_BACKGROUND
                effect = 0
            }
            1 -> effect = effect or TextStyle.BOLD
            2 -> effect = effect or TextStyle.DIM
            3 -> effect = effect or TextStyle.ITALIC
            4 -> {
                if (i + 1 <= argIndex && argsSubParams and (1 shl (i + 1)) != 0) {
                    i++
                    effect = if (args[i] == 0) effect and TextStyle.UNDERLINE.inv() else effect or TextStyle.UNDERLINE
                } else {
                    effect = effect or TextStyle.UNDERLINE
                }
            }
            5 -> effect = effect or TextStyle.BLINK
            7 -> effect = effect or TextStyle.INVERSE
            8 -> effect = effect or TextStyle.INVISIBLE
            9 -> effect = effect or TextStyle.STRIKETHROUGH
            22 -> effect = effect and (TextStyle.BOLD or TextStyle.DIM).inv()
            23 -> effect = effect and TextStyle.ITALIC.inv()
            24 -> effect = effect and TextStyle.UNDERLINE.inv()
            25 -> effect = effect and TextStyle.BLINK.inv()
            27 -> effect = effect and TextStyle.INVERSE.inv()
            28 -> effect = effect and TextStyle.INVISIBLE.inv()
            29 -> effect = effect and TextStyle.STRIKETHROUGH.inv()
            in 30..37 -> foreColor = code - 30
            38, 48, 58 -> {
                if (i + 2 > argIndex) {
                    i++
                    continue
                }
                i += extendedColor(code, i)
            }
            39 -> foreColor = TextStyle.COLOR_INDEX_FOREGROUND
            in 40..47 -> backColor = code - 40
            49 -> backColor = TextStyle.COLOR_INDEX_BACKGROUND
            in 90..97 -> foreColor = code - 90 + 8
            in 100..107 -> backColor = code - 100 + 8
            else -> Unit
        }
        i++
    }
}

private fun TerminalEmulator.extendedColor(code: Int, i: Int): Int {
    val firstArg = args[i + 1]
    when (firstArg) {
        2 -> {
            if (i + 4 > argIndex) return 1
            val red = getArg(i + 2, 0, false)
            val green = getArg(i + 3, 0, false)
            val blue = getArg(i + 4, 0, false)
            if (red in 0..255 && green in 0..255 && blue in 0..255) {
                val argb = (0xff shl 24) or (red shl 16) or (green shl 8) or blue
                when (code) {
                    38 -> foreColor = argb
                    48 -> backColor = argb
                }
            }
            return 4
        }
        5 -> {
            val color = getArg(i + 2, 0, false)
            if (color in 0 until TextStyle.NUM_INDEXED_COLORS) {
                when (code) {
                    38 -> foreColor = color
                    48 -> backColor = color
                }
            }
            return 2
        }
        else -> return 1
    }
}
