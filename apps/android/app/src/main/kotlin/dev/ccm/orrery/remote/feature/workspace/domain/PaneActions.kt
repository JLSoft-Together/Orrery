package dev.ccm.orrery.remote.feature.workspace.domain

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val MAX_SESSION_ALIAS = 80
const val MAX_TAB_NAME = 100
const val PROMPT_MAX = 2000

enum class PaneAction { Stop, RenameTab, RenameSession, Move, Reopen, Compact, Close }

data class ActionItem(val action: PaneAction, val enabled: Boolean)

fun actionItems(pane: PaneInfo, model: WorkspaceModel, full: Boolean, chat: Boolean = full): List<ActionItem> = buildList {
    if (pane.isAgent && pane.isRunning) add(ActionItem(PaneAction.Stop, chat))
    add(ActionItem(PaneAction.RenameTab, full))
    if (pane.isTerm && pane.terminalId != null) add(ActionItem(PaneAction.RenameSession, full))
    add(ActionItem(PaneAction.Move, full && model.tabs.size > 1))
    add(ActionItem(PaneAction.Reopen, full && model.closedCount > 0))
    if (pane.isTerm && pane.agent != null) add(ActionItem(PaneAction.Compact, full))
    add(ActionItem(PaneAction.Close, full))
}

sealed interface PaneTarget {
    data object Chat : PaneTarget

    data object Terminal : PaneTarget
}

fun paneTarget(pane: PaneInfo, chatEnabled: Boolean): PaneTarget =
    if (pane.isAgent && chatEnabled) PaneTarget.Chat else PaneTarget.Terminal

fun nameOrNull(name: String): JsonPrimitive = if (name.isEmpty()) JsonNull else JsonPrimitive(name)

fun renameTabFields(tabKey: String, name: String): JsonObject = buildJsonObject {
    put("tabKey", JsonPrimitive(tabKey))
    put("name", nameOrNull(name))
}

fun renameSessionFields(terminalId: String, alias: String): JsonObject = buildJsonObject {
    put("terminalId", JsonPrimitive(terminalId))
    put("alias", nameOrNull(alias))
}

fun moveFields(paneKey: String, tabKey: String): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("tabKey", JsonPrimitive(tabKey))
}

fun paneKeyFields(paneKey: String): JsonObject = buildJsonObject { put("paneKey", JsonPrimitive(paneKey)) }

data class OpenPaneForm(
    val dir: String? = null,
    val preset: String = "claude",
    val prompt: String = "",
    val submit: Boolean = false,
    val busy: Boolean = false,
) {
    val agentic: Boolean get() = preset != "shell"
    val canSubmitToggle: Boolean get() = prompt.trim().isNotEmpty()

    fun canOpen(online: Boolean, full: Boolean): Boolean = dir != null && online && full && !busy

    fun fields(): JsonObject? {
        val target = dir ?: return null
        val text = prompt.trim()
        return buildJsonObject {
            put("cwd", JsonPrimitive(target))
            put("preset", JsonPrimitive(preset))
            if (agentic && text.isNotEmpty()) put("prompt", JsonPrimitive(text))
            if (agentic && text.isNotEmpty() && submit) put("submit", JsonPrimitive(true))
        }
    }
}
