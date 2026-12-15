package dev.ccm.orrery.remote.feature.chat.ui

import android.content.res.Resources
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.chat.domain.ChatSys
import dev.ccm.orrery.remote.feature.chat.domain.ChatSysKind
import dev.ccm.orrery.remote.feature.chat.domain.ChatToolCat
import dev.ccm.orrery.remote.feature.chat.domain.RowSummary
import dev.ccm.orrery.remote.feature.chat.domain.orderedSummary
import dev.ccm.orrery.remote.feature.chat.domain.catOfTool
import java.util.Locale

fun Resources.toolVerb(cat: ChatToolCat, tool: String): String = when (cat) {
    ChatToolCat.Edit -> getString(R.string.chat_verb_edit)
    ChatToolCat.Run -> getString(R.string.chat_verb_run)
    ChatToolCat.Read -> getString(R.string.chat_verb_read)
    ChatToolCat.Search -> getString(R.string.chat_verb_search)
    ChatToolCat.Web -> getString(R.string.chat_verb_web)
    ChatToolCat.Agent -> getString(R.string.chat_verb_agent)
    ChatToolCat.Other -> tool
}

fun Resources.liveVerb(cat: ChatToolCat, tool: String): String = when (cat) {
    ChatToolCat.Edit -> getString(R.string.chat_live_edit)
    ChatToolCat.Run -> getString(R.string.chat_live_run)
    ChatToolCat.Read -> getString(R.string.chat_live_read)
    ChatToolCat.Search -> getString(R.string.chat_live_search)
    ChatToolCat.Web -> getString(R.string.chat_live_web)
    ChatToolCat.Agent -> getString(R.string.chat_live_agent)
    ChatToolCat.Other -> tool
}

private fun Resources.summaryPart(cat: ChatToolCat, n: Int): String {
    val id = when (cat) {
        ChatToolCat.Edit -> R.plurals.chat_sum_edit
        ChatToolCat.Run -> R.plurals.chat_sum_run
        ChatToolCat.Read -> R.plurals.chat_sum_read
        ChatToolCat.Search -> R.plurals.chat_sum_search
        ChatToolCat.Web -> R.plurals.chat_sum_web
        ChatToolCat.Agent -> R.plurals.chat_sum_agent
        ChatToolCat.Other -> R.plurals.chat_sum_other
    }
    return getQuantityString(id, n, n)
}

fun Resources.toolSummary(sum: Map<ChatToolCat, Int>): String {
    val parts = orderedSummary(sum).map { (cat, n) -> summaryPart(cat, n) }
    if (parts.isEmpty()) return getString(R.string.chat_sum_none)
    val text = parts.joinToString(", ")
    return text.substring(0, 1).uppercase(Locale.ROOT) + text.substring(1)
}

fun Resources.sysText(item: ChatSys): String {
    val base = getString(
        when (item.kind) {
            ChatSysKind.Stop -> R.string.chat_sys_stop
            ChatSysKind.Error -> R.string.chat_sys_error
            ChatSysKind.Limit -> R.string.chat_sys_limit
            ChatSysKind.Compact -> R.string.chat_sys_compact
        },
    )
    val extra = item.text
    return if (extra.isNullOrEmpty()) base else "$base: $extra"
}

fun Resources.liveText(tool: String?, summary: String?): String {
    if (tool == null) return getString(R.string.chat_working)
    return listOfNotNull(liveVerb(catOfTool(tool), tool), summary).joinToString(" ")
}

fun Resources.waitLabel(waitText: String?): String = when (waitText) {
    "permission" -> getString(R.string.inbox_reason_permission)
    "question" -> getString(R.string.inbox_reason_question)
    null, "other" -> getString(R.string.chip_waiting)
    else -> waitText
}

fun Resources.summaryText(summary: RowSummary, statusLabel: Int): String = when (summary) {
    is RowSummary.Working -> liveText(summary.tool, summary.toolSummary)
    is RowSummary.Question -> summary.text
    is RowSummary.Wait -> waitLabel(summary.waitText)
    is RowSummary.LastText -> summary.text
    RowSummary.Status -> getString(statusLabel)
}
