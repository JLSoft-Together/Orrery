package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.feature.monitor.domain.Elapsed
import dev.ccm.orrery.remote.feature.monitor.domain.clockText
import dev.ccm.orrery.remote.feature.monitor.domain.compactCount
import dev.ccm.orrery.remote.feature.monitor.domain.megabytes
import dev.ccm.orrery.remote.feature.monitor.domain.parseIsoMillis
import dev.ccm.orrery.remote.feature.monitor.domain.shortElapsed
import java.time.ZoneId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ElapsedTest {
    @Test
    fun shortElapsedBuckets() {
        assertEquals(Elapsed.LessThanMinute, shortElapsed(-5))
        assertEquals(Elapsed.LessThanMinute, shortElapsed(59_999))
        assertEquals(Elapsed.Minutes(1), shortElapsed(60_000))
        assertEquals(Elapsed.Minutes(59), shortElapsed(59 * 60_000L + 59_000))
        assertEquals(Elapsed.Hours(1), shortElapsed(3_600_000))
        assertEquals(Elapsed.Hours(23), shortElapsed(23 * 3_600_000L))
        assertEquals(Elapsed.Days(2), shortElapsed(48 * 3_600_000L))
    }

    @Test
    fun compactCountAndMegabytes() {
        assertEquals("999", compactCount(999))
        assertEquals("1.0k", compactCount(1000))
        assertEquals("182.0k", compactCount(182_000))
        assertEquals("2.5M", compactCount(2_500_000))
        assertEquals("0.5 MB", megabytes(1L shl 19))
        assertEquals("1.0 MB", megabytes(1L shl 20))
    }

    @Test
    fun clockUsesZone() {
        val millis = parseIsoMillis("2026-12-15T10:05:00Z")!!
        assertEquals("10:05", clockText(millis, ZoneId.of("UTC")))
        assertEquals("17:05", clockText(millis, ZoneId.of("Asia/Ho_Chi_Minh")))
    }

    @Test
    fun isoParsingAcceptsZonedOffsetAndLocal() {
        val utc = ZoneId.of("UTC")
        val z = parseIsoMillis("2026-12-15T10:00:00.000Z", utc)!!
        assertEquals(z, parseIsoMillis("2026-12-15T17:00:00+07:00", utc))
        assertEquals(z, parseIsoMillis("2026-12-15T10:00:00", utc))
        assertNull(parseIsoMillis("nope", utc))
        assertNull(parseIsoMillis(null, utc))
        assertNull(parseIsoMillis("", utc))
    }
}
