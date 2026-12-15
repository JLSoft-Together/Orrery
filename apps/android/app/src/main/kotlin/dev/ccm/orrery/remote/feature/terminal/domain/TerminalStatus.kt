package dev.ccm.orrery.remote.feature.terminal.domain

import kotlinx.serialization.json.JsonObject

data class TerminalStatus(
    val deskCols: Int,
    val deskRows: Int,
    val exited: Boolean = false,
    val exitCode: Int? = null,
    val error: String? = null,
    val queued: Int = 0,
) {
    fun on(event: JsonObject): TerminalStatus = when (PtyJson.string(event["t"])) {
        "pty.ready" -> withDesk(event).copy(exited = false, exitCode = null, error = null)
        "pty.resized" -> withDesk(event)
        "pty.snapshot" -> if (PtySnapshot.parse(event) == null) this else withDesk(event)
        "pty.exit" -> copy(exited = true, exitCode = PtyJson.number(event["code"])?.toInt())
        "pty.error" -> copy(error = PtyJson.string(event["error"]) ?: "internal")
        "pty.queued" -> copy(queued = PtyJson.int(event["bytes"]) ?: 0)
        "pty.flushed" -> copy(queued = 0)
        else -> this
    }

    fun withDesk(event: JsonObject): TerminalStatus {
        val cols = PtyJson.number(event["cols"]) ?: return this
        val rows = PtyJson.number(event["rows"]) ?: return this
        return copy(deskCols = cols.toInt(), deskRows = rows.toInt())
    }
}
