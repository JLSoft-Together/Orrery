package dev.ccm.orrery.remote.feature.terminal.domain

object TerminalZoom {
    const val USER_MAX_FONT = 28f
    const val MIN_FONT = 1f
    const val MAX_FIT_FONT = 18f
    const val FONT_VERSION = 1
    const val PAD_H = 4f
    const val PAD_V = 2f
    const val LINE_HEIGHT = 2380f / 2048f
    const val PERSIST_EPSILON = 0.05f

    fun key(paneKey: String): String = "term.font.v$FONT_VERSION.$paneKey"

    fun clamp(value: Float, min: Float, max: Float = USER_MAX_FONT): Float {
        if (value.isNaN()) return min
        if (max < min) return min
        return value.coerceIn(min, max)
    }

    fun pinch(base: Float, startSpan: Float, span: Float, min: Float, max: Float = USER_MAX_FONT): Float {
        if (startSpan <= 0f || span <= 0f) return clamp(base, min, max)
        return clamp(base * span / startSpan, min, max)
    }

    fun parse(raw: String?): Float? {
        val value = raw?.toFloatOrNull() ?: return null
        if (!value.isFinite() || value <= 0f) return null
        return value
    }

    fun fitFont(cols: Int, widthDp: Float, cellWidthAt: (Float) -> Float): Float {
        val room = widthDp - PAD_H * 2
        if (cols < 1 || room <= 0f) return MIN_FONT
        val base = 12f
        var font = (base * room / (cols * cellWidthAt(base))).coerceIn(MIN_FONT, MAX_FIT_FONT)
        var i = 0
        while (i < 4 && font > MIN_FONT) {
            if (cols * cellWidthAt(font) <= room) break
            font = maxOf(MIN_FONT, font * 0.98f)
            i++
        }
        return font
    }

    fun effective(user: Float?, fit: Float): Float = if (user == null) fit else clamp(user, fit)

    fun toSave(user: Float?, fit: Float): Float? =
        if (user == null || user <= fit + PERSIST_EPSILON) null else clamp(user, fit)

    fun keysFit(roomDp: Float, typing: Boolean, fontScale: Float): Boolean {
        if (typing) return roomDp >= 360f
        return roomDp >= 520f * fontScale.coerceIn(1f, 1.6f)
    }
}
