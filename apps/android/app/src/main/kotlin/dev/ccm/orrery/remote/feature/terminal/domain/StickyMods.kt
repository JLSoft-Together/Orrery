package dev.ccm.orrery.remote.feature.terminal.domain

enum class ModState {
    Off,
    Once,
    Locked,
    ;

    fun next(): ModState = when (this) {
        Off -> Once
        Once -> Locked
        Locked -> Off
    }
}

data class StickyMods(val ctrl: ModState = ModState.Off, val alt: ModState = ModState.Off) {
    val any: Boolean
        get() = ctrl != ModState.Off || alt != ModState.Off

    fun toggleCtrl(): StickyMods = copy(ctrl = ctrl.next())

    fun toggleAlt(): StickyMods = copy(alt = alt.next())

    fun reset(): StickyMods = if (any) StickyMods() else this

    fun take(): Taken {
        val next = copy(
            ctrl = if (ctrl == ModState.Once) ModState.Off else ctrl,
            alt = if (alt == ModState.Once) ModState.Off else alt,
        )
        return Taken(next, ctrl != ModState.Off, alt != ModState.Off)
    }

    fun apply(data: String): Applied {
        if (!any || data.codePointCount(0, data.length) != 1 || data.codePointAt(0) < 0x20) return Applied(this, data)
        val taken = take()
        var out = if (taken.ctrl) controlChar(data) else data
        if (taken.alt) out = "\u001b$out"
        return Applied(taken.mods, out)
    }

    data class Taken(val mods: StickyMods, val ctrl: Boolean, val alt: Boolean)

    data class Applied(val mods: StickyMods, val text: String)

    companion object {
        fun controlChar(ch: String): String {
            if (ch.length != 1) return ch
            val code = ch[0].code
            if (code == 0x20 || code == 0x40 || code == 0x32) return "\u0000"
            if (code == 0x3f) return "\u007f"
            val upper = if (code in 0x61..0x7a) code - 0x20 else code
            if (upper in 0x40..0x5f) return (upper - 0x40).toChar().toString()
            return ch
        }
    }
}
