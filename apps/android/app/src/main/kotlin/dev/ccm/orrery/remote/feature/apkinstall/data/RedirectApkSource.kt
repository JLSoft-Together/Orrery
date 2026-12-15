package dev.ccm.orrery.remote.feature.apkinstall.data

import dev.ccm.orrery.remote.feature.apkinstall.engine.APK_IDLE_TIMEOUT_MILLIS
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkResponse
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkSource
import java.io.IOException
import java.net.URI
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.Call
import okhttp3.OkHttpClient
import okhttp3.Request

const val APK_MAX_REDIRECTS = 5
const val APK_RELEASE_USER_AGENT = "orrery-remote"

fun isGithubDownload(raw: String): Boolean {
    val uri = try {
        URI(raw)
    } catch (error: Exception) {
        return false
    }
    if (uri.scheme != "https" || uri.userInfo != null) return false
    val host = uri.host ?: return false
    return host == "github.com" || host.endsWith(".githubusercontent.com")
}

class RedirectApkSource(
    private val allowed: (String) -> Boolean = ::isGithubDownload,
    private val client: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(APK_CONNECT_TIMEOUT_MILLIS, TimeUnit.MILLISECONDS)
        .readTimeout(APK_IDLE_TIMEOUT_MILLIS, TimeUnit.MILLISECONDS)
        .followRedirects(false)
        .followSslRedirects(false)
        .build(),
) : ApkSource {
    @Volatile
    private var call: Call? = null

    override suspend fun open(url: String): ApkResponse = withContext(Dispatchers.IO) {
        var target = url
        for (hop in 0..APK_MAX_REDIRECTS) {
            if (!allowed(target)) throw IOException("host")
            val c = client.newCall(Request.Builder().url(target).header("Accept-Encoding", "identity").header("User-Agent", APK_RELEASE_USER_AGENT).build())
            call = c
            val response = c.execute()
            if (response.code in 300..399) {
                val location = response.header("Location")
                response.close()
                if (location == null) throw IOException("location")
                target = response.request.url.resolve(location)?.toString() ?: throw IOException("location")
                continue
            }
            val body = response.body
            val length = body.contentLength().takeIf { it >= 0 }
            if (response.code != 200) response.close()
            return@withContext ApkResponse(response.code, length) { sink ->
                withContext(Dispatchers.IO) {
                    body.byteStream().use { input ->
                        val buf = ByteArray(65_536)
                        while (true) {
                            val n = input.read(buf)
                            if (n < 0) break
                            if (!sink(buf.copyOf(n))) break
                        }
                    }
                    response.close()
                }
            }
        }
        throw IOException("redirects")
    }

    override fun close() {
        call?.cancel()
        call = null
    }
}
