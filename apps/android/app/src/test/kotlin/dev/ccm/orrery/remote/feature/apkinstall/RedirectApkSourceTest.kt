package dev.ccm.orrery.remote.feature.apkinstall

import dev.ccm.orrery.remote.feature.apkinstall.data.RedirectApkSource
import dev.ccm.orrery.remote.feature.apkinstall.data.isGithubDownload
import kotlinx.coroutines.test.runTest
import okhttp3.Interceptor
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Protocol
import okhttp3.Response
import okhttp3.ResponseBody.Companion.toResponseBody
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import java.io.IOException

class RedirectApkSourceTest {
    private val seen = mutableListOf<String>()

    private fun source(routes: Map<String, Pair<Int, String>>): RedirectApkSource {
        val client = OkHttpClient.Builder().followRedirects(false).followSslRedirects(false).addInterceptor(
            Interceptor { chain ->
                val url = chain.request().url.toString()
                seen += url
                val (code, value) = routes[url] ?: (404 to "")
                val builder = Response.Builder().request(chain.request()).protocol(Protocol.HTTP_1_1).code(code).message("x")
                if (code in 300..399) builder.header("Location", value)
                builder.body((if (code == 200) value else "").toResponseBody("application/octet-stream".toMediaType())).build()
            },
        ).build()
        return RedirectApkSource(client = client)
    }

    @Test
    fun followsGithubRedirectToCdnAndStreamsBody() = runTest {
        val s = source(
            mapOf(
                "https://github.com/a/b/x.apk" to (302 to "https://objects.githubusercontent.com/blob/x"),
                "https://objects.githubusercontent.com/blob/x" to (200 to "payload"),
            ),
        )
        val response = s.open("https://github.com/a/b/x.apk")
        assertEquals(200, response.status)
        assertEquals(7L, response.length)
        val got = StringBuilder()
        response.body { got.append(String(it)); true }
        assertEquals("payload", got.toString())
    }

    @Test
    fun redirectToForeignHostIsRefusedBeforeRequest() = runTest {
        val s = source(mapOf("https://github.com/a/b/x.apk" to (302 to "https://evil.com/x")))
        try {
            s.open("https://github.com/a/b/x.apk")
            fail("expected IOException")
        } catch (e: IOException) {
            assertEquals("host", e.message)
        }
        assertEquals(listOf("https://github.com/a/b/x.apk"), seen)
    }

    @Test
    fun redirectLoopStopsAfterFiveHops() = runTest {
        val s = source(mapOf("https://github.com/loop" to (302 to "https://github.com/loop")))
        try {
            s.open("https://github.com/loop")
            fail("expected IOException")
        } catch (e: IOException) {
            assertEquals("redirects", e.message)
        }
        assertEquals(6, seen.size)
    }

    @Test
    fun nonOkStatusIsReturnedNotThrown() = runTest {
        assertEquals(404, source(emptyMap()).open("https://github.com/missing").status)
    }

    @Test
    fun hostRule() {
        assertTrue(isGithubDownload("https://release-assets.githubusercontent.com/x"))
        assertFalse(isGithubDownload("http://github.com/x"))
        assertFalse(isGithubDownload("https://github.com.evil.io/x"))
    }
}
