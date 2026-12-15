package dev.ccm.orrery.remote.feature.queue.domain

class QueueSlot(
    val id: Int,
    var pane: QueuePane,
    var tabName: String,
    val firstSeen: Long,
) {
    var signature: String = queueSignature(pane)
    var since: Long? = queueSince(pane)
    var phase: QueuePhase = QueuePhase.Ready
    var skipped: Boolean = false
    var removed: Boolean = false
    var ignoreSnoozed: Boolean = false
    var pickedLabel: String? = null
    var snoozeMinutes: Int = 0
    var unsureCode: String? = null

    val key: String get() = pane.key
    val waitingSince: Long get() = since ?: firstSeen
    val open: Boolean get() = !removed && !skipped
    val busy: Boolean get() = phase == QueuePhase.Sending || phase == QueuePhase.PendingUndo
    val actionable: Boolean get() = phase == QueuePhase.Ready
    val canResend: Boolean get() = phase == QueuePhase.Ready || phase == QueuePhase.Unsure
}

private class Fresh(val tabName: String, val pane: QueuePane)

class QueueFlow(private val now: () -> Long) {
    private val slotMap = LinkedHashMap<String, QueueSlot>()
    private var retired = 0
    private var serial = 0

    val slots: List<QueueSlot> get() = slotMap.values.toList()

    val open: List<QueueSlot> get() = slotMap.values.filter { it.open }

    val current: QueueSlot? get() = open.firstOrNull()

    val total: Int get() = slotMap.size + retired

    val position: Int
        get() {
            val done = retired + slotMap.values.count { it.removed }
            return (done + 1).coerceIn(1, maxOf(total, 1))
        }

    val skippedCount: Int
        get() = slotMap.values.count { it.skipped && !it.removed && it.phase != QueuePhase.Gone }

    fun slot(paneKey: String): QueueSlot? = slotMap[paneKey]

    fun sync(workspace: QueueWorkspace, live: Boolean): Boolean {
        if (!live) return false
        var changed = false
        val seen = HashSet<String>()
        val fresh = ArrayList<Fresh>()
        for (tab in workspace.tabs) {
            for (pane in tab.panes) {
                val slot = slotMap[pane.key]
                if (slot == null) {
                    if (isQueueCandidate(pane)) fresh += Fresh(tab.name, pane)
                    continue
                }
                seen += pane.key
                if (update(slot, tab.name, pane, fresh)) changed = true
            }
        }
        for (slot in slotMap.values) {
            if (slot.key in seen || slot.removed) continue
            if (slot.phase == QueuePhase.Ready || slot.phase == QueuePhase.Stale || slot.phase == QueuePhase.Unsure) {
                slot.phase = QueuePhase.Gone
                changed = true
            }
        }
        val order = fresh.withIndex().associate { it.value.pane.key to it.index }
        val sorted = fresh.sortedWith { a, b ->
            val x = queueSince(a.pane)
            val y = queueSince(b.pane)
            when {
                x != null && y != null && x != y -> x.compareTo(y)
                x != null && y == null -> -1
                x == null && y != null -> 1
                else -> order.getValue(a.pane.key).compareTo(order.getValue(b.pane.key))
            }
        }
        for (item in sorted) {
            slotMap[item.pane.key] = QueueSlot(++serial, item.pane, item.tabName, now())
            changed = true
        }
        return changed
    }

    private fun update(slot: QueueSlot, tabName: String, pane: QueuePane, fresh: MutableList<Fresh>): Boolean {
        slot.tabName = tabName
        slot.pane = pane
        val asked = pane.asked
        if (slot.removed && slot.phase != QueuePhase.Sent && slot.phase != QueuePhase.Gone && isQueueCandidate(pane)) {
            replace(slot, tabName, pane, fresh)
            return true
        }
        return when (slot.phase) {
            QueuePhase.Ready -> {
                if (!pane.snoozed) slot.ignoreSnoozed = false
                when {
                    !asked || (pane.snoozed && !slot.ignoreSnoozed) -> {
                        slot.phase = QueuePhase.Gone
                        true
                    }
                    !pane.snoozed && queueSignature(pane) != slot.signature -> {
                        slot.phase = QueuePhase.Stale
                        true
                    }
                    else -> false
                }
            }
            QueuePhase.Stale -> {
                if (!asked) {
                    slot.phase = QueuePhase.Gone
                    true
                } else {
                    false
                }
            }
            QueuePhase.Sent, QueuePhase.Gone -> {
                if (slot.removed && isQueueCandidate(pane) && queueSignature(pane) != slot.signature) {
                    replace(slot, tabName, pane, fresh)
                    true
                } else {
                    false
                }
            }
            QueuePhase.Unsure -> when {
                !asked -> {
                    slot.phase = QueuePhase.Gone
                    true
                }
                queueSignature(pane) != slot.signature -> {
                    slot.phase = QueuePhase.Stale
                    true
                }
                else -> false
            }
            QueuePhase.Sending, QueuePhase.PendingUndo, QueuePhase.Snoozed -> false
        }
    }

    private fun replace(slot: QueueSlot, tabName: String, pane: QueuePane, fresh: MutableList<Fresh>) {
        slotMap.remove(slot.key)
        retired++
        fresh += Fresh(tabName, pane)
    }

    fun begin(paneKey: String, phase: QueuePhase) {
        val slot = slotMap[paneKey] ?: return
        slot.phase = phase
        if (phase != QueuePhase.Unsure) slot.unsureCode = null
        if (phase == QueuePhase.Snoozed) slot.ignoreSnoozed = true
    }

    fun resume(paneKey: String, afterUnsnooze: Boolean = false) {
        val slot = slotMap[paneKey] ?: return
        slot.ignoreSnoozed = afterUnsnooze
        val pane = slot.pane
        if (!pane.asked) {
            slot.phase = QueuePhase.Gone
            return
        }
        slot.phase = if (queueSignature(pane) != slot.signature && !pane.snoozed) QueuePhase.Stale else QueuePhase.Ready
    }

    fun refresh(paneKey: String) {
        val slot = slotMap[paneKey] ?: return
        val pane = slot.pane
        if (!pane.asked) {
            slot.phase = QueuePhase.Gone
            return
        }
        slot.signature = queueSignature(pane)
        slot.since = queueSince(pane)
        slot.phase = QueuePhase.Ready
    }

    fun skip(paneKey: String) {
        slotMap[paneKey]?.skipped = true
    }

    fun remove(paneKey: String) {
        slotMap[paneKey]?.removed = true
    }

    fun reviewSkipped() {
        for (slot in slotMap.values) if (slot.skipped) slot.skipped = false
    }
}
