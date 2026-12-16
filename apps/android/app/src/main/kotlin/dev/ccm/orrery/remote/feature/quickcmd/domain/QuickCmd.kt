package dev.ccm.orrery.remote.feature.quickcmd.domain

import dev.ccm.orrery.remote.feature.prompts.api.PROMPT_KIND_COMMAND
import dev.ccm.orrery.remote.feature.prompts.api.SavedPrompt

const val QUICK_KIND = PROMPT_KIND_COMMAND
const val QUICK_VAR_BRANCH = "branch"
const val QUICK_VAR_FILE = "file"

private val VAR_TOKEN = Regex("""\{([A-Za-z_][A-Za-z0-9_]*)\}""")

fun SavedPrompt.isQuick(): Boolean = kind == QUICK_KIND

fun quickCommands(items: List<SavedPrompt>): List<SavedPrompt> = items.filter { it.isQuick() }

fun pinnedFirst(items: List<SavedPrompt>, pins: Set<String>): List<SavedPrompt> {
    val (pinned, rest) = items.partition { it.id in pins }
    return pinned + rest
}

fun togglePin(pins: Set<String>, id: String): Set<String> = if (id in pins) pins - id else pins + id

fun prunePins(pins: Set<String>, items: List<SavedPrompt>): Set<String> {
    val ids = items.mapTo(HashSet()) { it.id }
    return pins.filterTo(LinkedHashSet()) { it in ids }
}

data class Expansion(val text: String, val missing: List<String>)

fun variablesOf(template: String): List<String> = VAR_TOKEN.findAll(template).map { it.groupValues[1] }.distinct().toList()

fun expandCommand(template: String, values: Map<String, String>): Expansion {
    val missing = LinkedHashSet<String>()
    val text = VAR_TOKEN.replace(template) { match ->
        val name = match.groupValues[1]
        val value = values[name]?.takeIf { it.isNotBlank() }
        if (value == null) {
            missing += name
            match.value
        } else {
            value.trim()
        }
    }
    return Expansion(singleLine(text), missing.toList())
}

fun singleLine(text: String): String = text.replace("\r\n", "\n").lines().joinToString(" ") { it.trim() }.trim()

fun quickValues(branch: String?, remembered: Map<String, String>): Map<String, String> {
    val values = HashMap(remembered)
    if (!branch.isNullOrBlank()) values[QUICK_VAR_BRANCH] = branch
    return values
}
