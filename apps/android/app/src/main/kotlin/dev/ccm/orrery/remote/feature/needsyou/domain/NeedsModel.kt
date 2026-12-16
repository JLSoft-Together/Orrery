package dev.ccm.orrery.remote.feature.needsyou.domain

import dev.ccm.orrery.remote.feature.inbox.api.MachineLive
import dev.ccm.orrery.remote.feature.inbox.api.NeedsItem

const val SNOOZE_MINUTES = 15

fun clashArgs(item: NeedsItem): List<String> = listOf(item.file?.trimEnd('/', '\\')?.substringAfterLast('/')?.substringAfterLast('\\')?.ifEmpty { null } ?: "?", item.peer ?: "?")

data class PushedCount(val count: Int, val at: Long)

sealed interface NeedsRow {
    val key: String
    val sortAt: Long?

    data class Pane(val item: NeedsItem) : NeedsRow {
        override val key: String get() = item.key
        override val sortAt: Long? get() = item.sinceMillis
    }

    data class Pushed(val machineId: String, val machineName: String, val count: Int, val at: Long) : NeedsRow {
        override val key: String get() = "pushed|$machineId"
        override val sortAt: Long? get() = at
    }
}

fun buildNeeds(
    items: List<NeedsItem>,
    machines: List<MachineLive>,
    pushed: Map<String, PushedCount>,
    hidden: Set<String> = emptySet(),
): List<NeedsRow> {
    val rows = ArrayList<NeedsRow>()
    items.filter { it.key !in hidden }.forEach { rows += NeedsRow.Pane(it) }
    val withPanes = items.map { it.machineId }.toSet()
    for (m in machines) {
        if (m.live || m.id in withPanes) continue
        val p = pushed[m.id] ?: continue
        if (p.count > 0) rows += NeedsRow.Pushed(m.id, m.name, p.count, p.at)
    }
    return rows.withIndex().sortedWith(
        Comparator { x, y ->
            val a = x.value.sortAt
            val b = y.value.sortAt
            when {
                a != null && b != null && a != b -> a.compareTo(b)
                a != null && b == null -> -1
                a == null && b != null -> 1
                else -> x.index.compareTo(y.index)
            }
        },
    ).map { it.value }
}

fun liveNeedsCount(items: List<NeedsItem>): Int = items.count { it.live }
