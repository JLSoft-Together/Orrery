package dev.ccm.orrery.remote.feature.terminal.domain

import kotlin.math.ceil

enum class ExtraKey(
    val id: String,
    val label: String?,
    val key: TermKey?,
    val shift: Boolean = false,
    val ctrl: Boolean = false,
    val text: String? = null,
    val repeats: Boolean = false,
) {
    Esc("esc", "Esc", TermKey.Escape),
    Tab("tab", "Tab", TermKey.Tab),
    Ctrl("ctrl", "Ctrl", null),
    Alt("alt", "Alt", null),
    ShiftTab("shift-tab", "Shift+Tab", TermKey.Tab, shift = true),
    CtrlC("ctrl-c", "^C", TermKey.KeyC, ctrl = true),
    Up("up", null, TermKey.Up, repeats = true),
    Down("down", null, TermKey.Down, repeats = true),
    Left("left", null, TermKey.Left, repeats = true),
    Right("right", null, TermKey.Right, repeats = true),
    Enter("enter", null, TermKey.Enter),
    Home("home", "Home", TermKey.Home),
    End("end", "End", TermKey.End),
    PageUp("pgup", "PgUp", TermKey.PageUp, repeats = true),
    PageDown("pgdn", "PgDn", TermKey.PageDown, repeats = true),
    Delete("del", "Del", TermKey.Delete, repeats = true),
    Backspace("bksp", "Bksp", TermKey.Backspace, repeats = true),
    CtrlD("ctrl-d", "^D", null, text = "\u0004"),
    CtrlZ("ctrl-z", "^Z", null, text = "\u001a"),
    CtrlL("ctrl-l", "^L", null, text = "\u000c"),
    CtrlR("ctrl-r", "^R", null, text = "\u0012"),
    CtrlA("ctrl-a", "^A", null, text = "\u0001"),
    CtrlE("ctrl-e", "^E", null, text = "\u0005"),
    Pipe("pipe", "|", null, text = "|"),
    Slash("slash", "/", null, text = "/"),
    Tilde("tilde", "~", null, text = "~"),
    Dash("dash", "-", null, text = "-"),
    Redirect("redirect", ">", null, text = ">"),
    ;

    val modifier: Boolean
        get() = this == Ctrl || this == Alt

    companion object {
        val SCROLLING = listOf(Esc, Tab, Ctrl, Alt, ShiftTab, CtrlC)
        val FIXED = listOf(Up, Down, Left, Right, Enter)
        val CHOOSABLE = entries.filter { it !in FIXED }

        fun byId(id: String): ExtraKey? = entries.firstOrNull { it.id == id }
    }
}

enum class PaneKeyKind(val id: String) {
    Agent("agent"),
    Shell("shell"),
    ;

    companion object {
        fun of(agent: String?): PaneKeyKind = if (agent == "claude" || agent == "codex") Agent else Shell
    }
}

object ExtraKeysConfig {
    val AGENT_DEFAULT: List<ExtraKey> = ExtraKey.SCROLLING
    val SHELL_DEFAULT: List<ExtraKey> = listOf(
        ExtraKey.Esc,
        ExtraKey.Tab,
        ExtraKey.Ctrl,
        ExtraKey.Alt,
        ExtraKey.CtrlC,
        ExtraKey.CtrlD,
        ExtraKey.CtrlL,
        ExtraKey.CtrlR,
        ExtraKey.Pipe,
        ExtraKey.Slash,
        ExtraKey.Tilde,
        ExtraKey.Dash,
        ExtraKey.Home,
        ExtraKey.End,
    )

    fun defaults(kind: PaneKeyKind): List<ExtraKey> = if (kind == PaneKeyKind.Agent) AGENT_DEFAULT else SHELL_DEFAULT

    fun resolve(kind: PaneKeyKind, saved: List<String>?): List<ExtraKey> {
        if (saved == null) return defaults(kind)
        val seen = HashSet<ExtraKey>()
        val keys = saved.mapNotNull { ExtraKey.byId(it) }.filter { it in ExtraKey.CHOOSABLE && seen.add(it) }
        return keys.ifEmpty { defaults(kind) }
    }

    fun encode(keys: List<ExtraKey>): String = keys.joinToString(",") { it.id }

    fun decode(raw: String?): List<String>? = raw?.split(',')?.map { it.trim() }?.filter { it.isNotEmpty() }

    fun available(selected: List<ExtraKey>): List<ExtraKey> = ExtraKey.CHOOSABLE.filter { it !in selected }

    fun toggle(selected: List<ExtraKey>, key: ExtraKey): List<ExtraKey> = when {
        key in selected -> if (selected.size > 1) selected - key else selected
        else -> selected + key
    }

    fun move(selected: List<ExtraKey>, key: ExtraKey, delta: Int): List<ExtraKey> {
        val from = selected.indexOf(key)
        val to = from + delta
        if (from < 0 || to !in selected.indices) return selected
        val out = selected.toMutableList()
        out.removeAt(from)
        out.add(to, key)
        return out
    }
}

class RepeatPlan(val firstDelayMillis: Long, val intervals: List<Long>) {
    fun delayAfter(count: Int): Long = if (count <= 0) firstDelayMillis else intervals[minOf(count - 1, intervals.lastIndex)]

    companion object {
        val Default = RepeatPlan(400L, listOf(90L, 90L, 90L, 90L, 90L, 60L, 60L, 60L, 60L, 60L, 40L))
    }
}

data class ExtraKeysLayout(val listWidth: Float, val more: Boolean) {
    companion object {
        const val GAP = 6f
        const val ARROW_GAP = 4f
        const val SIDE = 8f
        const val ARROW_WIDTH = 44f
        const val MORE_WIDTH = 22f
        const val HEIGHT = 52f

        fun widthOf(key: ExtraKey): Float {
            val label = key.label ?: return 44f
            val w = ceil(label.length * 8.4f + 14f)
            return if (w < 44f) 44f else w
        }

        val fixedWidth: Float
            get() = ExtraKey.FIXED.size * ARROW_WIDTH + (ExtraKey.FIXED.size - 1) * ARROW_GAP

        fun of(maxWidth: Float, keys: List<ExtraKey> = ExtraKey.SCROLLING, tail: Float = 0f): ExtraKeysLayout {
            val total = keys.sumOf { widthOf(it).toDouble() }.toFloat()
            val all = total + (keys.size - 1) * GAP + tail
            val room = maxWidth - SIDE * 2 - fixedWidth
            if (all + SIDE <= room) return ExtraKeysLayout(all, false)
            val avail = room - MORE_WIDTH
            var count = 0
            var width = 0f
            for (k in keys) {
                val w = widthOf(k) + if (count > 0) GAP else 0f
                if (width + w > avail) break
                width += w
                count++
            }
            if (count == 0) width = widthOf(keys.first())
            return ExtraKeysLayout(width, true)
        }
    }
}
