package dev.ccm.orrery.remote.feature.viewers.domain.diff

import dev.ccm.orrery.remote.feature.viewers.domain.objects
import dev.ccm.orrery.remote.feature.viewers.domain.samePath
import dev.ccm.orrery.remote.feature.viewers.domain.str
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonArray

data class AgentPane(val tabKey: String, val key: String, val title: String, val branch: String?, val cwd: String?)

fun agentPanes(tabs: JsonArray, root: String): List<AgentPane> {
    val out = ArrayList<AgentPane>()
    for (tab in tabs.objects()) {
        val tabKey = tab["key"].str() ?: continue
        for (pane in tab["panes"].objects()) {
            val key = pane["key"].str() ?: continue
            val kind = pane["kind"].str() ?: "term"
            val agent = pane["agent"].str()
            if (kind != "term" || (agent != "claude" && agent != "codex")) continue
            val cwd = pane["cwd"].str()
            if (root.isNotEmpty() && cwd != null && !samePath(cwd, root)) continue
            out += AgentPane(tabKey, key, pane["title"].str() ?: key, pane["branch"].str(), cwd)
        }
    }
    return out
}

sealed interface ReviewSendStep {
    data object Empty : ReviewSendStep

    data class Denied(val need: RoleNeed) : ReviewSendStep

    data object NoAgent : ReviewSendStep

    data class Deliver(val pane: AgentPane) : ReviewSendStep

    data class Pick(val panes: List<AgentPane>) : ReviewSendStep
}

fun reviewSendStep(count: Int, role: DeviceRole, panes: List<AgentPane>): ReviewSendStep = when {
    count == 0 -> ReviewSendStep.Empty
    !roleAllows(role, RoleNeed.Chat) -> ReviewSendStep.Denied(RoleNeed.Chat)
    panes.isEmpty() -> ReviewSendStep.NoAgent
    panes.size == 1 -> ReviewSendStep.Deliver(panes.first())
    else -> ReviewSendStep.Pick(panes)
}
