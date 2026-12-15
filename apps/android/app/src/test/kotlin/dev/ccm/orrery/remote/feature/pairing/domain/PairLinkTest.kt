package dev.ccm.orrery.remote.feature.pairing.domain

import dev.ccm.orrery.remote.remote.pairing.FakePairCrypto
import java.net.URLEncoder
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairLinkTest {
    private fun parse(link: String) = PairLinkParser.parse(link)

    @Test
    fun acceptsSchemeHostPairAndAQParameter() {
        assertEquals("{\"a\":1}", parse("orrery-remote://pair?q=%7B%22a%22%3A1%7D"))
        assertEquals("abc", parse("ORRERY-REMOTE://Pair?x=1&q=abc#frag"))
    }

    @Test
    fun rejectsMissingOrEmptyQ() {
        assertNull(parse("orrery-remote://pair"))
        assertNull(parse("orrery-remote://pair?q="))
        assertNull(parse("orrery-remote://pair?x=1"))
    }

    @Test
    fun rejectsQOver640BytesAndAcceptsExactly640() {
        assertEquals(640, parse("orrery-remote://pair?q=${"a".repeat(640)}")!!.length)
        assertNull(parse("orrery-remote://pair?q=${"a".repeat(641)}"))
    }

    @Test
    fun countsBytesNotCharacters() {
        val q = URLEncoder.encode("é".repeat(321), "UTF-8")
        assertNull(parse("orrery-remote://pair?q=$q"))
    }

    @Test
    fun rejectsControlCharacters() {
        assertNull(parse("orrery-remote://pair?q=a%00b"))
        assertNull(parse("orrery-remote://pair?q=a%0Ab"))
        assertNull(parse("orrery-remote://pair?q=%zz"))
    }

    @Test
    fun rejectsForeignHostsAndSchemes() {
        assertNull(parse("orrery-remote://m?q=abc"))
        assertNull(parse("orrery-remote://other?q=abc"))
        assertNull(parse("https://pair/?q=abc"))
        assertNull(parse("other://pair?q=abc"))
        assertNull(parse("orrery-remote://m/abc/p/b"))
        assertNull(parse("https://orrery-relay.jinvu.workers.dev/o/m1/p1"))
    }

    private val lan = FakePairCrypto.decodeQr(FakePairCrypto.qrText(name = "Studio PC", lan = listOf("192.168.1.20:4320")))
    private val loop = FakePairCrypto.decodeQr(FakePairCrypto.qrText(lan = listOf("127.0.0.1:4320")))
    private val mixed = FakePairCrypto.decodeQr(FakePairCrypto.qrText(lan = listOf("127.0.0.1:4320", "192.168.1.20:4320")))
    private val same = listOf("192.168.1.5")
    private val other = listOf("10.9.9.9")

    @Test
    fun shellRequestShowsUsbSourceAndAddressAndPairsOnSameSubnet() {
        val request = PairRequest("q", fromShell = true)
        val info = PairConfirmRules.build(request, lan, same)
        assertEquals(PairConfirmInfo("Studio PC", PairSourceKind.Usb, PairAddress.Ip("192.168.1.20"), blocked = false), info)
        assertTrue(PairConfirmRules.build(request, lan, other).blocked)
    }

    @Test
    fun deviceExtraIsLabelledAndLoopbackSkipsTheSubnetCheck() {
        val request = PairRequest("q", fromShell = false)
        assertEquals(PairSourceKind.Device, PairConfirmRules.build(request, lan, same).source)
        assertFalse(PairConfirmRules.needsSubnetCheck(request, mixed))
        assertFalse(PairConfirmRules.build(request, mixed, null).blocked)
        assertEquals(PairAddress.Ip("192.168.1.20"), PairConfirmRules.build(request, mixed, null).address)
        assertEquals(PairAddress.Usb, PairConfirmRules.build(request, loop, null).address)
    }

    @Test
    fun webLinkAlwaysChecksTheSubnet() {
        val request = PairRequest("q", fromShell = false, fromLink = true)
        assertTrue(PairConfirmRules.needsSubnetCheck(request, mixed))
        assertEquals(PairSourceKind.Web, PairConfirmRules.build(request, lan, same).source)
        assertTrue(PairConfirmRules.build(request, lan, other).blocked)
        assertEquals(PairAddress.Ip("127.0.0.1"), PairConfirmRules.build(request, loop, same).address)
    }

    @Test
    fun theSameRequestWithin2sIsDroppedADifferentOneIsNot() {
        var now = 0L
        val gate = PairRequestGate({ now })
        val a = PairRequest("qr1", fromShell = true)
        assertTrue(gate.accept(a))
        now = 1_999
        assertFalse(gate.accept(a))
        assertTrue(gate.accept(PairRequest("qr3", fromShell = true)))
        now = 3_000
        assertFalse(gate.accept(PairRequest("qr3", fromShell = true)))
        now = 7_001
        assertTrue(gate.accept(PairRequest("qr3", fromShell = true)))
    }
}
