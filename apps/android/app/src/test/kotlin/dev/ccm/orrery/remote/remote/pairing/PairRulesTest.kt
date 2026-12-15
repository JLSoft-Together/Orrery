package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.remote.connection.RelayUrls
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairRulesTest {
    private val v2Vector =
        "eyJ2IjoyLCJtYWNoaW5lIjoibWFjaGluZS0wMDAxIiwibmFtZSI6IlN0dWRpbyIsImxhbiI6WyIxOTIuMTY4LjEuMjA6NDMxOCIsIjEwLjAuMC43OjQzMjAiXSwicmVsYXkiOiJodHRwczovL29ycmVyeS1yZWxheS5leGFtcGxlLndvcmtlcnMuZGV2IiwicHQiOiJ0aWNrZXQtMDAwMS1BQUFBQUFBQUFBIiwibWtleSI6IkI2Tjh2QlFnazhpM1Zkd2JFT2hzdENZM1N0RnFxRlB0QzlfQXNyaHRISHciLCJjb2RlIjoid2NMRHhNWEd4OGpKeXN2TXpjN1AwQSIsImV4cCI6MTkwMDAwMDAwMH0"
    private val v1Vector =
        "eyJ2IjoxLCJtYWNoaW5lIjoibWFjaGluZS0wMDAxIiwibmFtZSI6IlN0dWRpbyIsImhvc3QiOiIxOTIuMTY4LjEuMjAiLCJwb3J0Ijo0MzE4LCJta2V5IjoiQjZOOHZCUWdrOGkzVmR3YkVPaHN0Q1kzU3RGcXFGUHRDOV9Bc3JodEhIdyIsImNvZGUiOiJ3Y0xEeE1YR3g4akp5c3ZNemM3UDBBIiwiZXhwIjoxOTAwMDAwMDAwfQ"

    @Test
    fun readsEveryLanRouteAndTheTicketFromAV2QrNoneFromV1() {
        val routes = readQrRoutes(v2Vector)
        assertEquals(listOf(LanEndpoint("192.168.1.20", 4318), LanEndpoint("10.0.0.7", 4320)), routes.lan)
        assertEquals("ticket-0001-AAAAAAAAAA", routes.ticket)
        val old = readQrRoutes(v1Vector)
        assertTrue(old.lan.isEmpty())
        assertNull(old.ticket)
        assertTrue(readQrRoutes("garbage!").lan.isEmpty())
    }

    @Test
    fun endpointRejectsIpv6BadPortsAndEmptyHosts() {
        assertEquals(LanEndpoint("h", 1), endpointOf("h:1"))
        assertNull(endpointOf(":4320"))
        assertNull(endpointOf("fe80::1:4320"))
        assertNull(endpointOf("h:0"))
        assertNull(endpointOf("h:65536"))
        assertNull(endpointOf("h:12a"))
    }

    @Test
    fun relayPairUrlPutsTheTicketInPtNeverInT() {
        assertEquals("wss://r.dev/p/m%201?pt=a-b_c", RelayUrls.pair("https://r.dev/", "m 1", "a-b_c"))
        assertEquals("wss://r.dev/p/a%20b?t=x%2By%2F%3D", RelayUrls.phone("https://r.dev/", "a b", "x+y/="))
    }

    @Test
    fun sameSubnetMatchesDifferentDoesNot() {
        assertTrue(PairAddressRules.sameSubnet24("192.168.1.20", "192.168.1.55"))
        assertFalse(PairAddressRules.sameSubnet24("192.168.1.20", "192.168.2.20"))
        assertFalse(PairAddressRules.sameSubnet24("10.0.0.1", "192.168.0.1"))
    }

    @Test
    fun garbageAddressesNeverMatch() {
        assertFalse(PairAddressRules.sameSubnet24("abc", "192.168.1.1"))
        assertFalse(PairAddressRules.sameSubnet24("192.168.1", "192.168.1.1"))
        assertFalse(PairAddressRules.sameSubnet24("192.168.1.300", "192.168.1.1"))
        assertFalse(PairAddressRules.sameSubnet24("fe80::1", "fe80::2"))
    }

    @Test
    fun anyQrAddressAgainstAnyPhoneAddress() {
        assertTrue(PairAddressRules.lanMatchesPhone(listOf("10.1.1.1", "192.168.1.9"), listOf("172.16.0.2", "192.168.1.5")))
        assertFalse(PairAddressRules.lanMatchesPhone(listOf("10.1.1.1"), listOf("192.168.1.5")))
        assertFalse(PairAddressRules.lanMatchesPhone(emptyList(), listOf("192.168.1.5")))
        assertFalse(PairAddressRules.lanMatchesPhone(listOf("192.168.1.9"), emptyList()))
    }

    @Test
    fun firstIpSkipsLoopbackOnlyWhenAsked() {
        val mixed = FakePairCrypto.decodeQr(FakePairCrypto.qrText(lan = listOf("127.0.0.1:4320", "192.168.1.20:4320")))
        assertEquals("127.0.0.1", PairAddressRules.firstIp(mixed))
        assertEquals("192.168.1.20", PairAddressRules.firstIp(mixed, skipLoopback = true))
        val loop = FakePairCrypto.decodeQr(FakePairCrypto.qrText(lan = listOf("127.0.0.1:4320")))
        assertNull(PairAddressRules.firstIp(loop, skipLoopback = true))
        assertTrue(PairAddressRules.hasLoopback(loop))
        val plain = FakePairCrypto.decodeQr(FakePairCrypto.qrText(host = "10.0.0.2", port = 4320))
        assertEquals("10.0.0.2", PairAddressRules.firstIp(plain, skipLoopback = true))
    }
}
