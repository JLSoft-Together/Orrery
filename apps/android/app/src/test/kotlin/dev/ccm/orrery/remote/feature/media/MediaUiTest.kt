package dev.ccm.orrery.remote.feature.media

import android.Manifest
import android.net.Uri
import androidx.activity.ComponentActivity
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.ActivityOptionsCompat
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.down
import androidx.compose.ui.test.up
import androidx.test.core.app.ApplicationProvider
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.ui.ChatComposer
import dev.ccm.orrery.remote.feature.chat.ui.ComposerActions
import dev.ccm.orrery.remote.feature.chat.ui.ComposerSlots
import dev.ccm.orrery.remote.feature.media.domain.Dictation
import dev.ccm.orrery.remote.feature.media.ui.MediaViewModel
import dev.ccm.orrery.remote.feature.media.ui.MicAction
import dev.ccm.orrery.remote.feature.media.ui.PhotoAction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class MediaUiTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val toasts = mutableListOf<UiText>()
    private val launched = mutableListOf<Any?>()
    private var pickResult: Any? = Uri.parse("content://media/photo/1")
    private var permissionResult = true

    private val registry = object : ActivityResultRegistry() {
        override fun <I : Any?, O : Any?> onLaunch(requestCode: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
            launched += input
            val result: Any? = when (contract) {
                is ActivityResultContracts.RequestPermission -> permissionResult
                is ActivityResultContracts.TakePicture -> true
                else -> pickResult
            }
            @Suppress("UNCHECKED_CAST")
            dispatchResult(requestCode, result as O)
        }
    }

    private val owner = object : ActivityResultRegistryOwner {
        override val activityResultRegistry: ActivityResultRegistry = registry
    }

    private fun show(source: FakeMediaSource = FakeMediaSource(), engine: FakeSpeechEngine = FakeSpeechEngine().apply { offline = true }, io: FakeImageIo = FakeImageIo()) {
        val vm = MediaViewModel("m", source, io, memPrefs())
        val dictation = Dictation(engine, memPrefs())
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                CompositionLocalProvider(LocalActivityResultRegistryOwner provides owner) {
                    ChatComposer(
                        hint = "Message",
                        enabled = true,
                        working = false,
                        actions = ComposerActions({ _, _ -> }, {}),
                        slots = ComposerSlots(
                            photo = { onPath -> PhotoAction(vm, "/w/api", true, onPath, { toasts += it }) },
                            mic = { draft -> MicAction(dictation, true, draft.get, draft.set, { toasts += it }) },
                        ),
                    )
                }
            }
        }
        rule.waitForIdle()
    }

    private fun grantMic() {
        shadowOf(rule.activity).grantPermissions(Manifest.permission.RECORD_AUDIO)
    }

    @Test
    fun noPhotoButtonWithoutTheDesktopCapButTheMicStays() {
        show(FakeMediaSource(cap = false))
        assertEquals(0, rule.onAllNodesCount("chat-photo"))
        rule.onNodeWithTag("chat-mic").assertIsDisplayed()
    }

    @Test
    fun aViewerWithoutFullRoleSeesNoPhotoButton() {
        show(FakeMediaSource(role = "chat"))
        assertEquals(0, rule.onAllNodesCount("chat-photo"))
    }

    @Test
    fun pickingAGalleryPhotoUploadsAddsThePathAndOffersTheGitignore() {
        val source = FakeMediaSource()
        show(source)
        rule.onNodeWithTag("chat-photo").performClick()
        rule.onNodeWithTag("photo-gallery").performClick()
        rule.waitUntil(5000) { source.fake.of("fs.put").isNotEmpty() }
        rule.waitUntil(5000) { rule.onAllNodesCount("orrery-dialog-confirm") > 0 }
        rule.onNodeWithTag("chat-input").assertTextContains("/w/api/.orrery/inbox/a.jpg", substring = true)
        assertTrue(UiText.Res(R.string.media_sent) in toasts)
        rule.onNodeWithTag("orrery-dialog-cancel").performClick()
        rule.waitForIdle()
        assertEquals(0, rule.onAllNodesCount("orrery-dialog-confirm"))
    }

    @Test
    fun cameraWithoutPermissionAsksAndAFlatNoShowsTheMessage() {
        show()
        permissionResult = false
        rule.onNodeWithTag("chat-photo").performClick()
        rule.onNodeWithTag("photo-camera").performClick()
        rule.waitForIdle()
        assertTrue(launched.contains(Manifest.permission.CAMERA))
        assertTrue(UiText.Res(R.string.media_camera_denied) in toasts)
    }

    @Test
    fun holdingTheMicFillsTheBoxAndNeverSends() {
        grantMic()
        val engine = FakeSpeechEngine().apply { offline = true }
        show(engine = engine)
        rule.onNodeWithTag("chat-mic").performTouchInput { down(center) }
        rule.mainClock.advanceTimeBy(800)
        rule.waitForIdle()
        assertEquals(1, engine.listens)
        engine.result!!("hello world", false)
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("hello world")
        rule.onNodeWithTag("chat-mic").performTouchInput { up() }
        rule.waitForIdle()
        assertEquals(1, engine.stops)
    }

    @Test
    fun aShortTapOnTheMicOnlyShowsTheHint() {
        val engine = FakeSpeechEngine()
        show(engine = engine)
        rule.onNodeWithTag("chat-mic").performClick()
        rule.waitForIdle()
        assertTrue(UiText.Res(R.string.media_mic_hint) in toasts)
        assertEquals(0, engine.listens)
    }

    @Test
    fun holdingWithoutMicPermissionShowsTheRationaleThenAsks() {
        permissionResult = false
        val engine = FakeSpeechEngine()
        show(engine = engine)
        rule.onNodeWithTag("chat-mic").performTouchInput { down(center) }
        rule.mainClock.advanceTimeBy(800)
        rule.waitForIdle()
        rule.onNodeWithTag("orrery-dialog-confirm").assertIsDisplayed()
        assertEquals(0, engine.listens)
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        rule.waitForIdle()
        assertTrue(launched.contains(Manifest.permission.RECORD_AUDIO))
        assertTrue(UiText.Res(R.string.media_mic_denied) in toasts)
    }

    @Test
    fun aRefusedOnlineQuestionShowsTheRefusedMessage() {
        grantMic()
        val engine = FakeSpeechEngine()
        show(engine = engine)
        rule.onNodeWithTag("chat-mic").performTouchInput { down(center) }
        rule.mainClock.advanceTimeBy(800)
        rule.waitForIdle()
        rule.onNodeWithTag("orrery-dialog-cancel").performClick()
        rule.waitForIdle()
        assertTrue(UiText.Res(R.string.media_mic_refused) in toasts)
        assertEquals(0, engine.listens)
    }

    private fun androidx.compose.ui.test.junit4.AndroidComposeTestRule<*, *>.onAllNodesCount(tag: String): Int =
        onAllNodes(androidx.compose.ui.test.hasTestTag(tag)).fetchSemanticsNodes().size
}
