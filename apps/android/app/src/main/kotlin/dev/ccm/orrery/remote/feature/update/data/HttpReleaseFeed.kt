package dev.ccm.orrery.remote.feature.update.data

import android.content.Context
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_FEED_URL
import dev.ccm.orrery.remote.feature.update.domain.parseRelease
import dev.ccm.orrery.remote.feature.update.engine.AppBuild
import dev.ccm.orrery.remote.feature.update.engine.FeedResult
import dev.ccm.orrery.remote.feature.update.engine.ReleaseFeed
import java.io.IOException
import java.util.concurrent.TimeUnit
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json
import okhttp3.OkHttpClient
import okhttp3.Request

const val UPDATE_FEED_TIMEOUT_SECONDS = 10L
const val UPDATE_FEED_MAX_BYTES = 2L * 1024 * 1024
const val UPDATE_USER_AGENT = "orrery-remote"

class HttpReleaseFeed(
    private val url: String = UPDATE_FEED_URL,
    private val io: CoroutineDispatcher = Dispatchers.IO,
    private val client: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(UPDATE_FEED_TIMEOUT_SECONDS, TimeUnit.SECONDS)
        .readTimeout(UPDATE_FEED_TIMEOUT_SECONDS, TimeUnit.SECONDS)
        .callTimeout(UPDATE_FEED_TIMEOUT_SECONDS * 2, TimeUnit.SECONDS)
        .build(),
) : ReleaseFeed {
    override suspend fun latest(): FeedResult = withContext(io) {
        val request = Request.Builder()
            .url(url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", UPDATE_USER_AGENT)
            .build()
        try {
            client.newCall(request).execute().use { response ->
                if (response.code == 404) return@use FeedResult.Found(null)
                if (!response.isSuccessful) return@use FeedResult.Failure(offline = false)
                val source = response.body.source()
                source.request(UPDATE_FEED_MAX_BYTES + 1)
                if (source.buffer.size > UPDATE_FEED_MAX_BYTES) return@use FeedResult.Failure(offline = false)
                FeedResult.Found(parseRelease(Json.parseToJsonElement(source.readUtf8())))
            }
        } catch (error: CancellationException) {
            throw error
        } catch (error: SerializationException) {
            FeedResult.Failure(offline = false)
        } catch (error: IllegalArgumentException) {
            FeedResult.Failure(offline = false)
        } catch (error: IOException) {
            FeedResult.Failure(offline = true)
        }
    }
}

fun readAppBuild(context: Context, versionName: String): AppBuild {
    val updated = try {
        context.packageManager.getPackageInfo(context.packageName, 0).lastUpdateTime.takeIf { it > 0 }
    } catch (error: Exception) {
        null
    }
    return AppBuild(versionName, updated)
}
