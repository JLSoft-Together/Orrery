package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.menuItemFor

const val ROW_MENU_MAX = 3
const val ROW_LABEL_MAX = 24

data class RowChoice(val item: RemoteMenuItem, val label: String)

data class RowMenuPlan(val menu: RemoteMenu, val choices: List<RowChoice>) {
    val inline: Boolean get() = choices.isNotEmpty()
}

fun cutMenuLabel(text: String): String {
    val clean = buildString {
        text.codePoints().forEach { cp -> appendCodePoint(if (isDroppedRune(cp)) 0x20 else cp) }
    }.replace(Regex("\\s+"), " ").trim()
    val points = clean.codePoints().toArray()
    if (points.size <= ROW_LABEL_MAX) return clean
    return String(points, 0, ROW_LABEL_MAX)
}

private fun isDroppedRune(r: Int): Boolean =
    r < 0x20 || r in 0x7F..0x9F || r in 0x200B..0x200F || r in 0x202A..0x202E || r in 0x2066..0x2069

fun rowMenuPlan(pane: ChatPane): RowMenuPlan? {
    if (pane.rail != PaneRail.Asked || !pane.isTerm) return null
    val menu = pane.menu ?: return null
    if (menu.items.isEmpty()) return null
    val simple = menu.items.none { it.checked != null || it.submit }
    val all = menu.items.filter { menuItemFor(menu, menu.sig, it.index) != null }
    val fits = simple && all.isNotEmpty() && all.size <= ROW_MENU_MAX
    if (!fits) return RowMenuPlan(menu, emptyList())
    val choices = ArrayList<RowChoice>()
    for (item in all) {
        val label = cutMenuLabel(item.label)
        if (label.isEmpty()) return RowMenuPlan(menu, emptyList())
        choices += RowChoice(item, label)
    }
    return RowMenuPlan(menu, choices)
}
