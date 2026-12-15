package dev.ccm.orrery.remote.remote.ffi

import dev.ccm.orrery.ffi.decodeQr
import dev.ccm.orrery.ffi.pushOpen
import dev.ccm.orrery.ffi.staticPublicKey
import dev.ccm.orrery.ffi.testkitPairStartFixed
import dev.ccm.orrery.ffi.testkitSealRaw
import dev.ccm.orrery.ffi.testkitSessionStartFixed
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class FfiVectorSuite(vectorsJson: String, pushJson: String) {
    private val v: JsonObject = Json.parseToJsonElement(vectorsJson).jsonObject
    private val p: JsonObject = Json.parseToJsonElement(pushJson).jsonObject
    private val failures = ArrayList<String>()

    private fun JsonObject.s(key: String): String = getValue(key).jsonPrimitive.content
    private fun JsonObject.o(key: String): JsonObject = getValue(key).jsonObject
    private fun JsonObject.h(key: String): ByteArray = hex(s(key))

    private fun check(name: String, ok: Boolean) {
        if (!ok) failures += name
    }

    fun runAll(): List<String> {
        failures.clear()
        qr()
        staticKey()
        pair()
        session()
        push()
        return failures.toList()
    }

    private fun qr() {
        val info = decodeQr(v.o("pair").s("qr"))
        check("qr.machine", info.machine == v.s("machineId"))
        check("qr.mkey", info.mkey.contentEquals(v.h("desktopStaticPublic")))
        check("qr.exp", info.exp.toLong() == v.s("exp").toLong())
    }

    private fun staticKey() {
        check("static.phone", staticPublicKey(v.h("phoneStaticPrivate")).contentEquals(v.h("phoneStaticPublic")))
        check("static.desktop", staticPublicKey(v.h("desktopStaticPrivate")).contentEquals(v.h("desktopStaticPublic")))
    }

    private fun pair() {
        val pair = v.o("pair")
        val start = testkitPairStartFixed(
            v.h("phoneStaticPrivate"), pair.s("qr"), v.s("deviceId"), v.s("deviceName"),
            v.s("now").toULong(), pair.h("phoneEphemeralPrivate"),
        )
        check("pair.msg1", start.msg1.contentEquals(pair.h("msg1")))
        val done = start.handshake.finish(pair.h("msg2"))
        check("pair.msg3", done.msg3.contentEquals(pair.h("msg3")))
        check("pair.machine", done.machineId == v.s("machineId"))
        check("pair.desktopKey", done.desktopKey.contentEquals(v.h("desktopStaticPublic")))
        val sealed = testkitSealRaw(done.channel, pair.s("transportPlaintext").toByteArray())
        check("pair.transport", sealed.contentEquals(pair.h("transportPhoneToDesktop")))
        check("pair.open", !done.channel.isClosed())
    }

    private fun session() {
        val s = v.o("session")
        val start = testkitSessionStartFixed(v.h("phoneStaticPrivate"), v.h("desktopStaticPublic"), v.s("deviceId"), s.h("phoneEphemeralPrivate"))
        check("session.msg1", start.msg1.contentEquals(s.h("msg1")))
        val channel = start.handshake.finish(s.h("msg2"))
        val sealed = testkitSealRaw(channel, s.s("transportPlaintext").toByteArray())
        check("session.transport", sealed.contentEquals(s.h("transportPhoneToDesktop")))
        val framed = channel.seal(0u, 0u, "{\"t\":\"ping\"}".toByteArray(), false)
        check("session.frame", framed.size == 1 && framed[0].isNotEmpty())
    }

    private fun push() {
        val plain = pushOpen(p.h("devicePrivate"), p.h("desktopPublic"), p.s("machine"), p.s("kind"), p.s("e"))
        check("push.plain", plain != null && String(plain).trimEnd() == p.s("plain"))
        check("push.wrongKind", pushOpen(p.h("devicePrivate"), p.h("desktopPublic"), p.s("machine"), "done", p.s("e")) == null)
        check("push.wrongMachine", pushOpen(p.h("devicePrivate"), p.h("desktopPublic"), "other", p.s("kind"), p.s("e")) == null)
    }

    companion object {
        fun hex(text: String): ByteArray = ByteArray(text.length / 2) { i -> text.substring(i * 2, i * 2 + 2).toInt(16).toByte() }
    }
}
