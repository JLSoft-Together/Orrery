package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus

enum class MenuAction { Rename, Reconnect, Forget }

fun menuActionsFor(revoked: Boolean, link: LinkState?): List<MenuAction> {
    val canReconnect = !revoked && link?.status != LinkStatus.Revoked && link?.status != LinkStatus.ProtoTooOld &&
        link?.status != LinkStatus.Ready
    return buildList {
        add(MenuAction.Rename)
        if (canReconnect) add(MenuAction.Reconnect)
        add(MenuAction.Forget)
    }
}
