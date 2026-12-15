package dev.ccm.orrery.remote.feature.push

import dev.ccm.orrery.ffi.pushOpen
import dev.ccm.orrery.remote.feature.push.domain.ALERTS_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.ATTENTION_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushKeys
import dev.ccm.orrery.remote.feature.push.domain.PushMenu
import dev.ccm.orrery.remote.feature.push.domain.PushMenuItem
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import dev.ccm.orrery.remote.feature.push.domain.QUIET_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.RUNNING_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.SealOpener
import dev.ccm.orrery.remote.feature.push.domain.WaitingUpdate
import dev.ccm.orrery.remote.feature.push.domain.cutMenuLabel
import dev.ccm.orrery.remote.feature.push.domain.noticeSpec
import dev.ccm.orrery.remote.feature.push.domain.parsePushMenu
import dev.ccm.orrery.remote.feature.push.domain.parseSealed
import dev.ccm.orrery.remote.feature.push.domain.parseWaiting
import dev.ccm.orrery.remote.feature.push.domain.pushLink
import dev.ccm.orrery.remote.feature.push.domain.pushNotice
import dev.ccm.orrery.remote.feature.push.domain.pushTapData
import dev.ccm.orrery.remote.feature.push.domain.tapDataFor
import java.io.File
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PushDomainTest {
    @Test
    fun configNeedsAllFieldsAndSafeValues() {
        val ok = Json.parseToJsonElement("""{"t":"push.config","apiKey":"AIza_x","appId":"1:2:android:3","senderId":"2","projectId":"my-proj"}""")
        assertEquals(PushConfig("AIza_x", "1:2:android:3", "2", "my-proj"), PushConfig.tryParse(ok))
        assertNull(PushConfig.tryParse(Json.parseToJsonElement("""{"apiKey":"a b","appId":"1","senderId":"2","projectId":"p"}""")))
        assertNull(PushConfig.tryParse(Json.parseToJsonElement("""{"apiKey":"a","appId":"1","senderId":"2","projectId":"Bad_Project"}""")))
        assertNull(PushConfig.tryParse(Json.parseToJsonElement("""{"apiKey":"a","appId":"1","senderId":2,"projectId":"p"}""")))
    }

    @Test
    fun menuKeepsThreeUniqueCleanItems() {
        val raw = Json.parseToJsonElement(
            """{"sig":"abc","items":[{"index":1,"label":"Yes‮"},{"index":1,"label":"dup"},{"index":0,"label":"x"},{"index":2,"label":"  No   way  "},{"index":3,"label":"a very long label that will be cut"},{"index":4,"label":"four"}]}""",
        )
        val menu = parsePushMenu(raw)!!
        assertEquals("abc", menu.sig)
        assertEquals(listOf(1, 2, 3), menu.items.map { it.index })
        assertEquals("No way", menu.items[1].label)
        assertEquals(24, menu.items[2].label.length)
        assertEquals("Yes", cutMenuLabel("Yes‮"))
        assertNull(parsePushMenu(Json.parseToJsonElement("""{"sig":"bad sig","items":[{"index":1,"label":"a"}]}""")))
    }

    @Test
    fun waitingParsesCountLabelsAndClear() {
        assertEquals(WaitingUpdate(0), parseWaiting(mapOf("k" to "clear")))
        assertEquals(WaitingUpdate(999, listOf("a", "b")), parseWaiting(mapOf("w" to "5000", "wl" to """["a","b","c"]""")))
        assertEquals(WaitingUpdate(2, listOf("x", "y")), parseWaiting(mapOf("w" to " 2 ", "wl" to "x\ny\nz")))
        assertNull(parseWaiting(mapOf("w" to "-1")))
        assertNull(parseWaiting(mapOf("k" to "done")))
    }

    @Test
    fun linksAreBuiltOnlyFromSafeIds() {
        assertEquals("orrery-remote://m/m1", pushLink(mapOf("m" to "m1")))
        assertEquals("orrery-remote://m/m1/testdev", pushLink(mapOf("m" to "m1", "k" to "crash")))
        assertEquals("orrery-remote://m/m1/p/a%3A1", pushLink(mapOf("m" to "m1", "p" to "a:1")))
        assertEquals("orrery-remote://m/m1/p/p1?menu=s1&i=2", pushLink(mapOf("m" to "m1", "p" to "p1", "a" to "menu", "sig" to "s1", "i" to "2")))
        assertEquals("orrery-remote://m/m1/p/p1?stop=1", pushLink(mapOf("m" to "m1", "p" to "p1", "a" to "stop")))
        assertEquals("orrery-remote://sleep", pushLink(mapOf("k" to "sleep")))
        assertNull(pushLink(mapOf("m" to "../x")))
        assertNull(pushLink(mapOf("m" to "m1", "p" to "a/b")))
    }

    @Test
    fun tapPayloadPlusActionBecomesMenuOrStopLink() {
        val notice = PushNotice("m1", "question", "t", "b", true, pane = "p1", menu = PushMenu("s1", listOf(PushMenuItem(1, "Yes"))))
        val data = pushTapData(notice.payload)!!
        assertEquals(mapOf("m" to "m1", "p" to "p1", "sig" to "s1"), data)
        assertEquals("orrery-remote://m/m1/p/p1?menu=s1&i=1", pushLink(tapDataFor(data, "menu:1")))
        assertEquals("orrery-remote://m/m1/p/p1?stop=1", pushLink(tapDataFor(data, "stop")))
        assertNull(pushTapData("not json"))
    }

    @Test
    fun specPicksChannelByKindAndQuiet() {
        val base = PushNotice("m1", "question", "t", "b", false, pane = "p1", menu = PushMenu("s", listOf(PushMenuItem(1, "Yes"), PushMenuItem(2, "No"))))
        val normal = noticeSpec(base, FakeTexts)
        assertEquals(ATTENTION_CHANNEL, normal.channel)
        assertEquals(listOf("menu:1", "menu:2"), normal.actions.map { it.id })
        assertEquals(QUIET_CHANNEL, noticeSpec(base.copy(quiet = true), FakeTexts).channel)
        assertEquals(ALERTS_CHANNEL, noticeSpec(base.copy(kind = "crash", menu = null), FakeTexts).channel)
        val running = noticeSpec(base.copy(kind = "running", menu = null, startedAt = 5), FakeTexts)
        assertEquals(RUNNING_CHANNEL, running.channel)
        assertTrue(running.ongoing)
        assertEquals(5L, running.chronometerFrom)
        assertEquals(listOf("stop"), running.actions.map { it.id })
        assertEquals(listOf("open"), noticeSpec(base.copy(kind = "done", menu = null), FakeTexts).actions.map { it.id })
        assertEquals("m1:crash", base.copy(kind = "crash").tag)
        assertEquals("m1:p1", base.tag)
    }

    private val vector: JsonObject by lazy {
        val repo = File(System.getProperty("orrery.repo") ?: "../../..")
        Json.parseToJsonElement(File(repo, "apps/core/crates/ffi-remote/tests/push_seal_v2.json").readText()).jsonObject
    }

    private fun v(name: String) = vector[name]!!.jsonPrimitive.content

    @Test
    fun rustOpenedVectorBecomesSealedNoticeWithMachineLabel() = runTest {
        val data = mapOf("m" to v("machine"), "k" to v("kind"), "e" to v("e"), "v" to "2")
        val keys = PushKeys(own = { v("devicePrivate").hex() }, machine = { v("desktopPublic").hex() }, label = { "Mac" })
        val opener = SealOpener { p, d, m, k, s -> pushOpen(p, d, m, k, s) }
        val notice = pushNotice(data, keys, opener, FakeTexts)
        assertTrue(notice.sealed)
        assertEquals("Mac: Claude · Sửa lỗi · orrery", notice.title)
        assertEquals("Có chạy migration không?", notice.body)
        assertEquals("p1", notice.pane)
        val wrongKind = pushNotice(data + ("k" to "done"), keys, opener, FakeTexts)
        assertFalse(wrongKind.sealed)
        assertEquals("T:done", wrongKind.title)
        val noKey = pushNotice(data, PushKeys(own = { null }, machine = { v("desktopPublic").hex() }), opener, FakeTexts)
        assertFalse(noKey.sealed)
        val oldVersion = pushNotice(data + ("v" to "1"), keys, opener, FakeTexts)
        assertFalse(oldVersion.sealed)
    }

    @Test
    fun sealedPlainRejectsBadPane() {
        assertNull(parseSealed("""{"t":"x","b":"y","p":"bad/pane"}""".toByteArray()))
        assertNull(parseSealed("""{"t":"","b":"y"}""".toByteArray()))
        val ok = parseSealed("""{"t":"x","b":"y","wl":["one",2,"two","three"],"menu":{"sig":"s","items":[{"index":1,"label":"A"}]}}""".toByteArray())!!
        assertEquals(listOf("one", "two"), ok.labels)
        assertEquals(1, ok.menu!!.items.size)
    }
}
