package dev.ccm.orrery.remote.feature.settings.data

import android.app.LocaleManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidLocaleApplierTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val manager get() = context.getSystemService(LocaleManager::class.java)

    @Test
    fun switchingLanguageSetsAndClearsTheAppLocale() {
        val applier = AndroidLocaleApplier(context)
        applier.apply("vi")
        assertEquals("vi", manager.applicationLocales.toLanguageTags())
        applier.apply("en")
        assertEquals("en", manager.applicationLocales.toLanguageTags())
        applier.apply(null)
        assertTrue(manager.applicationLocales.isEmpty)
    }
}
