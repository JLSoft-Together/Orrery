package dev.ccm.orrery.remote.feature.chat.domain

data class OpenTarget(val paneKey: String, val sessionId: String?, val chat: Boolean)

fun openTarget(pane: ChatPane, chatEnabled: Boolean): OpenTarget = OpenTarget(pane.key, pane.sessionId, pane.isAgent && chatEnabled)
