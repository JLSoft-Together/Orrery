package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.domain.PtyItem
import dev.ccm.orrery.remote.remote.connection.FakeServer
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.connection.Rig
import dev.ccm.orrery.remote.remote.connection.plain
import dev.ccm.orrery.remote.remote.connection.rig
import dev.ccm.orrery.remote.remote.session.stringOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.serialization.json.JsonObject

@OptIn(ExperimentalCoroutinesApi::class)
class PtyBed(val test: TestScope, val rig: Rig, val conn: MachineConnection, val pty: PtyStreams) {
    val server: FakeServer
        get() = rig.servers.last()

    val commands: List<JsonObject>
        get() = server.commands

    fun count(type: String): Int = commands.count { it.stringOf("t") == type }

    suspend fun attach(session: String, pane: String? = null, tail: ByteArray? = null): PtyAttachment =
        pty.attach(session, 80, 24, pane, tail)

    fun collect(attachment: PtyAttachment): MutableList<String> {
        val got = mutableListOf<String>()
        test.backgroundScope.launch {
            for (item in attachment.feed) {
                got += when (item) {
                    is PtyItem.Output -> "out:" + item.bytes.toString(Charsets.UTF_8)
                    is PtyItem.Event -> item.type.orEmpty()
                }
            }
        }
        return got
    }

    fun collectEvents(attachment: PtyAttachment): MutableList<JsonObject> {
        val got = mutableListOf<JsonObject>()
        test.backgroundScope.launch {
            for (item in attachment.feed) if (item is PtyItem.Event) got += item.event
        }
        return got
    }

    fun inputs(): List<String> = server.ptyInput.map { it.toString(Charsets.UTF_8) }

    fun tick(millis: Long = 20) = rig.tick(millis)
}

suspend fun TestScope.ptyBed(): PtyBed {
    val r = rig(serverFactory = ::plain)
    val conn = r.connection()
    val pty = PtyStreams(conn, backgroundScope)
    conn.connect()
    r.tick()
    return PtyBed(this, r, conn, pty)
}

fun String.utf8(): ByteArray = toByteArray(Charsets.UTF_8)
