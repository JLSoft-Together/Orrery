package dev.ccm.orrery.remote.feature.push

import android.app.Application
import android.app.NotificationManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.ccm.orrery.remote.feature.notify.data.WaitingStore
import dev.ccm.orrery.remote.feature.push.data.AndroidPushNotifier
import dev.ccm.orrery.remote.feature.push.domain.PushMenu
import dev.ccm.orrery.remote.feature.push.domain.PushMenuItem
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidPushNotifierTest {
    private val context: Context = ApplicationProvider.getApplicationContext()
    private val manager = context.getSystemService(NotificationManager::class.java)

    @Test
    fun showsTaggedGroupedNoticeWithMenuActionsAndClearsPerMachine() = runBlocking {
        val notifier = AndroidPushNotifier(context) { FakeTexts }
        val menu = PushMenu("s1", listOf(PushMenuItem(1, "Yes"), PushMenuItem(2, "No")))
        notifier.show(PushNotice("m1", "question", "Claude", "Proceed?", true, pane = "p1", menu = menu))
        notifier.show(PushNotice("m2", "done", "Done", "ok", false, pane = "p2"))
        val active = manager.activeNotifications
        val main = active.first { it.tag == "m1:p1" }
        assertEquals("attention", main.notification.channelId)
        assertEquals(listOf("Yes", "No"), main.notification.actions.map { it.title.toString() })
        assertEquals("orrery:m1", main.notification.group)
        assertTrue(active.any { it.tag == "orrery:m1:summary" })
        notifier.clearMachine("m1")
        val left = manager.activeNotifications.map { it.tag }
        assertTrue(left.none { it.startsWith("m1:") || it == "orrery:m1:summary" })
        assertTrue("m2:p2" in left)
    }
}

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class WaitingStoreTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Test
    fun waitingStoreKeepsNewestAndPause() {
        WaitingStore.apply(context, 3, listOf("Fix", "Test", "More"), 2_000)
        WaitingStore.apply(context, 9, listOf("old"), 1_000)
        val s = WaitingStore.read(context)
        assertEquals(3, s.count)
        assertEquals(listOf("Fix", "Test"), s.labels)
        WaitingStore.setPausedUntil(context, 5_000)
        assertEquals(5_000L, WaitingStore.read(context).pausedUntil)
    }
}
