package dev.ccm.orrery.remote.feature.update

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.update.data.HttpReleaseFeed
import dev.ccm.orrery.remote.feature.update.domain.InstallMark
import dev.ccm.orrery.remote.feature.update.domain.ReleaseInfo
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_DISMISSED_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_FOUND_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_INSTALLED_KEY
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_PENDING_KEY
import dev.ccm.orrery.remote.feature.update.domain.parseRelease
import dev.ccm.orrery.remote.feature.update.domain.updateCheckKey
import dev.ccm.orrery.remote.feature.update.engine.AppBuild
import dev.ccm.orrery.remote.feature.update.engine.FeedResult
import dev.ccm.orrery.remote.feature.update.engine.ReleaseFeed
import dev.ccm.orrery.remote.feature.update.engine.UpdateController
import dev.ccm.orrery.remote.feature.update.engine.UpdatePhase
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import okhttp3.Interceptor
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Protocol
import okhttp3.Response
import okhttp3.ResponseBody.Companion.toResponseBody
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.IOException

private val newer: ReleaseInfo = parseRelease(Json.parseToJsonElement(releaseJson()))!!

private class FakeFeed(var result: FeedResult) : ReleaseFeed {
    var calls = 0

    override suspend fun latest(): FeedResult {
        calls += 1
        return result
    }
}

class UpdateControllerTest {
    private val kv = MemorySecureKv()
    private var now = 1_000_000L
    private var build = AppBuild("4.1.0", null)
    private val feed = FakeFeed(FeedResult.Found(newer))
    private val controller = UpdateController(kv, feed, { build }, { now })

    @Test
    fun launchCheckFindsUpdateStoresItAndStampsTime() = runTest {
        controller.checkOnLaunch()
        val s = controller.state.value
        assertEquals(UpdatePhase.Available, s.phase)
        assertTrue(s.showBanner)
        assertNotNull(kv.read(UPDATE_FOUND_KEY))
        assertEquals("1000000", kv.read(updateCheckKey("4.1.0")))
    }

    @Test
    fun launchCheckIsSkippedWithinTwelveHours() = runTest {
        controller.checkOnLaunch()
        now += 3_600_000
        controller.checkOnLaunch()
        assertEquals(1, feed.calls)
        now += 12 * 3_600_000L
        controller.checkOnLaunch()
        assertEquals(2, feed.calls)
    }

    @Test
    fun quietFailureKeepsStateButManualShowsOffline() = runTest {
        feed.result = FeedResult.Failure(offline = true)
        controller.checkOnLaunch()
        assertEquals(UpdatePhase.Idle, controller.state.value.phase)
        controller.checkNow()
        assertEquals(UpdatePhase.Offline, controller.state.value.phase)
        feed.result = FeedResult.Failure(offline = false)
        controller.checkNow()
        assertEquals(UpdatePhase.Failed, controller.state.value.phase)
    }

    @Test
    fun sameVersionIsUpToDateAndClearsFound() = runTest {
        build = AppBuild("4.2.0", null)
        controller.checkNow()
        assertEquals(UpdatePhase.UpToDate, controller.state.value.phase)
        assertNull(kv.read(UPDATE_FOUND_KEY))
    }

    @Test
    fun noReleaseFoundMeansUpToDate() = runTest {
        feed.result = FeedResult.Found(null)
        controller.checkNow()
        assertEquals(UpdatePhase.UpToDate, controller.state.value.phase)
    }

    @Test
    fun storedFoundShowsBannerBeforeNetworkAndDismissSticks() = runTest {
        controller.checkOnLaunch()
        controller.dismiss()
        assertFalse(controller.state.value.showBanner)
        assertEquals("4.2.0", kv.read(UPDATE_DISMISSED_KEY))
        val second = UpdateController(kv, FakeFeed(FeedResult.Failure(true)), { build }, { now })
        second.checkOnLaunch()
        assertEquals(UpdatePhase.Available, second.state.value.phase)
        assertFalse(second.state.value.showBanner)
    }

    @Test
    fun installedMarkRaisesEffectiveVersionAndHidesOldFound() = runTest {
        kv.write(UPDATE_INSTALLED_KEY, InstallMark("4.2.0", "a".repeat(64), 5).encode())
        kv.write(UPDATE_FOUND_KEY, dev.ccm.orrery.remote.feature.update.domain.releaseToJsonString(newer))
        feed.result = FeedResult.Found(null)
        controller.checkOnLaunch()
        assertEquals("4.2.0", controller.state.value.effective)
        assertNull(kv.read(UPDATE_FOUND_KEY))
        assertNull(controller.state.value.release)
    }

    @Test
    fun markInstallingWritesPendingOnlyWithDigest() = runTest {
        controller.markInstalling(newer.copy(apk = newer.apk!!.copy(sha256 = null)))
        assertNull(kv.read(UPDATE_PENDING_KEY))
        controller.markInstalling(newer)
        assertEquals("4.2.0", InstallMark.decode(kv.read(UPDATE_PENDING_KEY))!!.version)
    }

    @Test
    fun pendingMarkBecomesInstalledOnceAppWasUpdated() = runTest {
        kv.write(UPDATE_PENDING_KEY, InstallMark("4.2.0", "a".repeat(64), 500).encode())
        build = AppBuild("4.1.0", updateTimeMillis = 900)
        feed.result = FeedResult.Found(null)
        controller.checkOnLaunch()
        assertEquals("4.2.0", controller.state.value.effective)
        assertNull(kv.read(UPDATE_PENDING_KEY))
    }
}

class HttpReleaseFeedTest {
    private fun feed(code: Int, body: String = "", fail: Boolean = false): HttpReleaseFeed {
        val client = OkHttpClient.Builder().addInterceptor(
            Interceptor { chain ->
                if (fail) throw IOException("down")
                Response.Builder().request(chain.request()).protocol(Protocol.HTTP_1_1).code(code).message("x")
                    .body(body.toResponseBody("application/json".toMediaType())).build()
            },
        ).build()
        return HttpReleaseFeed(io = Dispatchers.Unconfined, client = client)
    }

    @Test
    fun okParsesRelease() = runTest {
        val r = feed(200, releaseJson()).latest() as FeedResult.Found
        assertEquals("4.2.0", r.release!!.version)
    }

    @Test
    fun notFoundMeansNoRelease() = runTest {
        assertNull((feed(404).latest() as FeedResult.Found).release)
    }

    @Test
    fun serverErrorAndBadJsonAreOnlineFailures() = runTest {
        assertEquals(FeedResult.Failure(false), feed(500).latest())
        assertEquals(FeedResult.Failure(false), feed(200, "{not json").latest())
    }

    @Test
    fun oversizedBodyIsRejected() = runTest {
        assertEquals(FeedResult.Failure(false), feed(200, "x".repeat(2 * 1024 * 1024 + 10)).latest())
    }

    @Test
    fun networkErrorIsOffline() = runTest {
        assertEquals(FeedResult.Failure(true), feed(200, fail = true).latest())
    }
}
