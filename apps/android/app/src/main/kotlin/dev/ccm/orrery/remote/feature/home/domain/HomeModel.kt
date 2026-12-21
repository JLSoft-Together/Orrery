package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.isConnecting
import dev.ccm.orrery.remote.remote.link.showsRetryBanner
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.Machine
import java.time.ZoneId

data class MachineFacts(
    val link: LinkState = LinkState(),
    val os: String? = null,
    val updatedAt: Long? = null,
    val stale: Boolean = true,
    val hasWorkspace: Boolean = false,
    val tally: PaneTally = PaneTally.None,
    val inboxWaiting: Int = 0,
)

sealed interface CardLine {
    data object Hidden : CardLine

    data class Panes(val count: Int) : CardLine

    data class OldData(val clock: String) : CardLine
}

data class MachineCardModel(
    val id: String,
    val title: String,
    val alias: String?,
    val originalName: String?,
    val revoked: Boolean,
    val link: LinkState?,
    val showsBanner: Boolean,
    val line: CardLine,
    val tally: PaneTally,
    val active: Boolean,
    val actions: List<MenuAction>,
)

data class DuplicateModel(val id: String, val title: String, val pairedOn: String, val revoked: Boolean, val link: LinkState)

enum class HomePhase { Connected, Connecting, Offline }

data class HomeModel(
    val cards: List<MachineCardModel>,
    val duplicates: List<DuplicateModel>,
    val allWaiting: Int,
    val empty: Boolean,
    val deadlineMillis: Long?,
    val phase: HomePhase = HomePhase.Connected,
)

fun homePhaseOf(cards: List<MachineCardModel>): HomePhase = when {
    cards.isEmpty() || cards.any { it.active } -> HomePhase.Connected
    cards.any { it.link == null || it.link.status.isConnecting() } -> HomePhase.Connecting
    else -> HomePhase.Offline
}

private fun linkOf(machine: Machine, facts: MachineFacts): LinkState =
    if (machine.revoked) LinkState(status = LinkStatus.Revoked) else facts.link

fun buildHomeModel(
    machines: List<Machine>,
    facts: Map<String, MachineFacts>,
    calm: CalmTracker,
    nowMillis: Long,
    zone: ZoneId = ZoneId.systemDefault(),
): HomeModel {
    calm.retain(machines.map { it.id }.toSet())
    fun factsOf(id: String): MachineFacts = facts[id] ?: MachineFacts()
    val ready = machines.filter { factsOf(it.id).link.status == LinkStatus.Ready }.map { it.id }.toSet()
    val groups = groupMachines(machines, ready)
    val labels = machineLabels(machines, zone) { factsOf(it).os }
    var deadline: Long? = null
    val cards = groups.primary.map { m ->
        val f = factsOf(m.id)
        val view = calm.view(m.id, linkOf(m, f), nowMillis)
        view.deadlineMillis?.let { d -> deadline = deadline?.let { minOf(it, d) } ?: d }
        val shown = view.link
        val line = when {
            f.stale && f.hasWorkspace && f.updatedAt != null && shown?.isReady != true -> CardLine.OldData(clockText(f.updatedAt, zone))
            f.hasWorkspace -> CardLine.Panes(f.tally.panes)
            else -> CardLine.Hidden
        }
        MachineCardModel(
            id = m.id,
            title = labels[m.id] ?: m.displayName,
            alias = m.alias,
            originalName = if (m.alias != null) m.name else null,
            revoked = m.revoked,
            link = shown,
            showsBanner = shown?.showsRetryBanner() == true,
            line = line,
            tally = f.tally,
            active = shown?.status == LinkStatus.Ready,
            actions = menuActionsFor(m.revoked, shown),
        )
    }
    val duplicates = groups.duplicates.map { m ->
        DuplicateModel(m.id, m.displayName, pairedDayText(m.pairedAt, zone), m.revoked, linkOf(m, factsOf(m.id)))
    }
    val waiting = switchableMachines(machines, ready).sumOf { factsOf(it.id).inboxWaiting }
    return HomeModel(cards, duplicates, waiting, machines.isEmpty(), deadline, homePhaseOf(cards))
}

fun MachineCardModel.retryable(): Boolean =
    !revoked && (link?.status == LinkStatus.Offline || link?.status == LinkStatus.Reconnecting)
