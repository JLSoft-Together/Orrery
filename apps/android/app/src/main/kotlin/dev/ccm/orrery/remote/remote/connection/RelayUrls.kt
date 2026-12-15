package dev.ccm.orrery.remote.remote.connection

object RelayUrls {
    private const val HEX = "0123456789ABCDEF"

    fun base(relay: String): String {
        var base = relay.trim()
        if (base.startsWith("https://")) {
            base = "wss://" + base.substring(8)
        } else if (base.startsWith("http://")) {
            base = "ws://" + base.substring(7)
        }
        return base.trimEnd('/')
    }

    fun phone(relay: String, machineId: String, token: String): String =
        "${base(relay)}/p/${encodeComponent(machineId)}?t=${encodeQueryComponent(token)}"

    fun pair(relay: String, machineId: String, ticket: String): String =
        "${base(relay)}/p/${encodeComponent(machineId)}?pt=${encodeQueryComponent(ticket)}"

    fun lan(host: String, port: Int): String {
        val bracketed = if (host.contains(':') && !host.startsWith("[")) "[$host]" else host
        return "ws://$bracketed:$port/remote"
    }

    fun encodeComponent(text: String): String = encode(text, "-_.!~*'()", spaceAsPlus = false)

    fun encodeQueryComponent(text: String): String = encode(text, "-._~", spaceAsPlus = true)

    private fun encode(text: String, safe: String, spaceAsPlus: Boolean): String = buildString {
        for (byte in text.toByteArray(Charsets.UTF_8)) {
            val c = byte.toInt() and 0xff
            val ch = c.toChar()
            when {
                ch in 'a'..'z' || ch in 'A'..'Z' || ch in '0'..'9' || (c < 0x80 && safe.indexOf(ch) >= 0) -> append(ch)
                ch == ' ' && spaceAsPlus -> append('+')
                else -> append('%').append(HEX[c shr 4]).append(HEX[c and 0xf])
            }
        }
    }
}
