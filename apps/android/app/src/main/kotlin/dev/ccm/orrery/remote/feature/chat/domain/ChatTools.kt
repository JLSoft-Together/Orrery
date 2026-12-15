package dev.ccm.orrery.remote.feature.chat.domain

fun catOfTool(tool: String?): ChatToolCat = when (tool.orEmpty()) {
    "Edit", "Write", "MultiEdit", "NotebookEdit", "apply_patch" -> ChatToolCat.Edit
    "Bash", "PowerShell", "shell", "exec_command", "local_shell" -> ChatToolCat.Run
    "Read", "NotebookRead" -> ChatToolCat.Read
    "Grep", "Glob", "LS", "ToolSearch" -> ChatToolCat.Search
    "WebFetch", "WebSearch" -> ChatToolCat.Web
    "Task", "Agent" -> ChatToolCat.Agent
    else -> ChatToolCat.Other
}

val TOOL_CAT_ORDER: List<ChatToolCat> = listOf(
    ChatToolCat.Edit,
    ChatToolCat.Run,
    ChatToolCat.Read,
    ChatToolCat.Search,
    ChatToolCat.Web,
    ChatToolCat.Agent,
    ChatToolCat.Other,
)

fun orderedSummary(sum: Map<ChatToolCat, Int>): List<Pair<ChatToolCat, Int>> =
    TOOL_CAT_ORDER.mapNotNull { cat -> (sum[cat] ?: 0).takeIf { it > 0 }?.let { cat to it } }
