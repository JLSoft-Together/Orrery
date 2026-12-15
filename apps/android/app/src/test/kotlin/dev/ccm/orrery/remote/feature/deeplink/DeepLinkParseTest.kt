package dev.ccm.orrery.remote.feature.deeplink

import dev.ccm.orrery.remote.feature.deeplink.api.DeepLinkInbox
import dev.ccm.orrery.remote.feature.deeplink.domain.DeepLink
import dev.ccm.orrery.remote.feature.deeplink.domain.PaneAction
import dev.ccm.orrery.remote.feature.deeplink.domain.parseDeepLink
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DeepLinkParseTest {
    @Test
    fun machineAndSubPages() {
        assertEquals(DeepLink.Machine("m1"), parseDeepLink("orrery-remote://m/m1"))
        assertEquals(DeepLink.Queue("m1"), parseDeepLink("orrery-remote://m/m1/queue"))
        assertEquals(DeepLink.TestDev("m1"), parseDeepLink("orrery-remote://m/m1/testdev"))
        assertEquals(DeepLink.Sleep, parseDeepLink("orrery-remote://sleep"))
    }

    @Test
    fun paneWithEncodedKey() {
        assertEquals(DeepLink.Pane("m1", "pane:1.a"), parseDeepLink("orrery-remote://m/m1/p/pane%3A1.a"))
    }

    @Test
    fun menuAndStopActions() {
        assertEquals(DeepLink.Pane("m1", "p1", PaneAction.Menu("abc_1", 2)), parseDeepLink("orrery-remote://m/m1/p/p1?menu=abc_1&i=2"))
        assertEquals(DeepLink.Pane("m1", "p1", PaneAction.Stop), parseDeepLink("orrery-remote://m/m1/p/p1?stop=1"))
    }

    @Test
    fun badMenuFallsBackToOpen() {
        assertEquals(DeepLink.Pane("m1", "p1"), parseDeepLink("orrery-remote://m/m1/p/p1?menu=abc&i=0"))
        assertEquals(DeepLink.Pane("m1", "p1"), parseDeepLink("orrery-remote://m/m1/p/p1?menu=abc&i=100"))
        assertEquals(DeepLink.Pane("m1", "p1"), parseDeepLink("orrery-remote://m/m1/p/p1?menu=a%20b&i=1"))
        assertEquals(DeepLink.Pane("m1", "p1"), parseDeepLink("orrery-remote://m/m1/p/p1?i=1"))
    }

    @Test
    fun appLinkOnRelayHost() {
        assertEquals(DeepLink.Pane("m1", "p1"), parseDeepLink("https://orrery-relay.jinvu.workers.dev/o/m1/p1"))
        assertNull(parseDeepLink("https://orrery-relay.jinvu.workers.dev/x/m1/p1"))
        assertNull(parseDeepLink("https://evil.example.com/o/m1/p1"))
        assertNull(parseDeepLink("http://orrery-relay.jinvu.workers.dev/o/m1/p1"))
    }

    @Test
    fun rejectsInvalid() {
        assertNull(parseDeepLink("orrery-remote://m/"))
        assertNull(parseDeepLink("orrery-remote://m/bad id"))
        assertNull(parseDeepLink("orrery-remote://m/m1/p"))
        assertNull(parseDeepLink("orrery-remote://m/m1/x/p1"))
        assertNull(parseDeepLink("orrery-remote://m/m1/p/a%2Fb"))
        assertNull(parseDeepLink("orrery-remote://other/m1"))
        assertNull(parseDeepLink("m1"))
        assertNull(parseDeepLink("orrery-remote://pair?q=abc"))
    }

    @Test
    fun inboxDedupesWithinWindowAndLocksExpiredSession() {
        var now = 1_000L
        var locks = 0
        val inbox = DeepLinkInbox({ now }, { locks += 1 })
        assertTrue(inbox.offerRaw("orrery-remote://m/m1"))
        assertEquals(1, locks)
        now += 500
        assertFalse(inbox.offerRaw("orrery-remote://m/m1"))
        assertEquals(1, locks)
        assertTrue(inbox.offerRaw("orrery-remote://m/m2"))
        now += 3_000
        assertTrue(inbox.offerRaw("orrery-remote://m/m1"))
        assertFalse(inbox.offerRaw("garbage"))
        val pending = inbox.pending.value
        assertNotNull(pending)
        inbox.consume(pending!!)
        assertNull(inbox.pending.value)
    }

    @Test
    fun heldLinkStaysPendingUntilConsumed() {
        val inbox = DeepLinkInbox({ 0L })
        inbox.offerRaw("orrery-remote://m/m1/p/p1")
        assertEquals(DeepLink.Pane("m1", "p1"), inbox.pending.value?.link)
        assertEquals(DeepLink.Pane("m1", "p1"), inbox.pending.value?.link)
    }
}

class PushLinkRoundTripTest {
    private fun link(vararg pairs: Pair<String, String>) = dev.ccm.orrery.remote.feature.push.domain.pushLink(mapOf(*pairs))?.let(::parseDeepLink)

    @Test
    fun pushLinksParseBackToTheSameTarget() {
        assertEquals(DeepLink.Sleep, link("k" to "sleep"))
        assertEquals(DeepLink.TestDev("m1"), link("m" to "m1", "k" to "crash"))
        assertEquals(DeepLink.Machine("m1"), link("m" to "m1"))
        assertEquals(DeepLink.Pane("m1", "w:1.2"), link("m" to "m1", "p" to "w:1.2"))
        assertEquals(DeepLink.Pane("m1", "p1", PaneAction.Menu("sig_1", 3)), link("m" to "m1", "p" to "p1", "a" to "menu", "sig" to "sig_1", "i" to "3"))
        assertEquals(DeepLink.Pane("m1", "p1", PaneAction.Stop), link("m" to "m1", "p" to "p1", "a" to dev.ccm.orrery.remote.feature.push.domain.STOP_ACTION_ID))
    }
}
