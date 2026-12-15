package dev.ccm.orrery.remote.feature.terminal.domain

enum class TermKey { Escape, Tab, Enter, Backspace, Delete, Up, Down, Left, Right, Home, End, PageUp, PageDown, KeyC }

object TerminalKeys {
    private const val ESC = "\u001b"

    fun encode(key: TermKey, shift: Boolean = false, ctrl: Boolean = false, alt: Boolean = false, appCursor: Boolean = false): String {
        val mod = 1 + (if (shift) 1 else 0) + (if (alt) 2 else 0) + (if (ctrl) 4 else 0)
        return when (key) {
            TermKey.Up -> cursor('A', mod, appCursor)
            TermKey.Down -> cursor('B', mod, appCursor)
            TermKey.Right -> cursor('C', mod, appCursor)
            TermKey.Left -> cursor('D', mod, appCursor)
            TermKey.Home -> cursor('H', mod, appCursor)
            TermKey.End -> cursor('F', mod, appCursor)
            TermKey.PageUp -> tilde(5, mod)
            TermKey.PageDown -> tilde(6, mod)
            TermKey.Delete -> tilde(3, mod)
            TermKey.Tab -> if (shift) "$ESC[Z" else prefixed("\t", alt)
            TermKey.Escape -> prefixed(ESC, alt)
            TermKey.Enter -> prefixed("\r", alt)
            TermKey.Backspace -> prefixed(if (ctrl) "\u0008" else "\u007f", alt)
            TermKey.KeyC -> prefixed(if (ctrl) "\u0003" else if (shift) "C" else "c", alt)
        }
    }

    fun paste(text: String, bracketed: Boolean): String = if (bracketed) "$ESC[200~$text$ESC[201~" else text

    private fun prefixed(seq: String, alt: Boolean): String = if (alt) ESC + seq else seq

    private fun cursor(code: Char, mod: Int, appCursor: Boolean): String = when {
        mod > 1 -> "$ESC[1;$mod$code"
        appCursor -> "${ESC}O$code"
        else -> "$ESC[$code"
    }

    private fun tilde(n: Int, mod: Int): String = if (mod > 1) "$ESC[$n;$mod~" else "$ESC[$n~"
}
