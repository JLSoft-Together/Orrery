package dev.ccm.orrery.remote.feature.push.domain

const val ATTENTION_CHANNEL = "attention"
const val RUNNING_CHANNEL = "running"
const val QUIET_CHANNEL = "attention_quiet"
const val ALERTS_CHANNEL = "alerts"
const val RUNNING_TIMEOUT_MILLIS = 6L * 60 * 60_000L
const val STOPPED_TIMEOUT_MILLIS = 60_000L

data class NoticeAction(val id: String, val label: String, val cancels: Boolean)

data class NoticeSpec(
    val channel: String,
    val high: Boolean,
    val silent: Boolean,
    val ongoing: Boolean = false,
    val autoCancel: Boolean = true,
    val timeoutMillis: Long? = null,
    val chronometerFrom: Long? = null,
    val status: Boolean = false,
    val actions: List<NoticeAction> = emptyList(),
)

fun noticeActions(notice: PushNotice, texts: PushTexts): List<NoticeAction> {
    if (notice.ongoing) {
        if (notice.machine == null || notice.pane == null) return emptyList()
        return listOf(NoticeAction(STOP_ACTION_ID, texts.actionStop, cancels = false))
    }
    if (notice.apk != null) return listOf(NoticeAction(INSTALL_ACTION_ID, texts.actionInstall, cancels = true))
    notice.menu?.let { menu -> return menu.items.take(PUSH_MENU_MAX).map { NoticeAction(menuActionId(it.index), it.label, cancels = false) } }
    if (notice.kind == "done" && notice.pane != null) return listOf(NoticeAction(OPEN_ACTION_ID, texts.actionOpen, cancels = true))
    return emptyList()
}

fun noticeSpec(notice: PushNotice, texts: PushTexts): NoticeSpec = when {
    notice.kind == STOPPED_KIND -> NoticeSpec(RUNNING_CHANNEL, high = false, silent = true, timeoutMillis = STOPPED_TIMEOUT_MILLIS, status = true)
    notice.ongoing -> NoticeSpec(
        RUNNING_CHANNEL,
        high = false,
        silent = true,
        ongoing = true,
        autoCancel = false,
        timeoutMillis = RUNNING_TIMEOUT_MILLIS,
        chronometerFrom = notice.startedAt,
        status = true,
        actions = noticeActions(notice, texts),
    )
    notice.alert && !notice.quiet -> NoticeSpec(ALERTS_CHANNEL, high = true, silent = false)
    notice.quiet -> NoticeSpec(QUIET_CHANNEL, high = false, silent = true, actions = noticeActions(notice, texts))
    else -> NoticeSpec(ATTENTION_CHANNEL, high = true, silent = false, actions = noticeActions(notice, texts))
}
