package dev.ccm.orrery.remote.arch

import com.lemonappdev.konsist.api.Konsist
import com.lemonappdev.konsist.api.verify.assertFalse
import org.junit.Test

class DesignSystemRulesTest {
    private val features = Konsist.scopeFromProduction().files
        .filter { it.packagee?.name.orEmpty().startsWith("dev.ccm.orrery.remote.feature.") }

    @Test
    fun featuresUseTokensNotColorLiterals() {
        features.assertFalse { Regex("""\bColor\(\s*0x""").containsMatchIn(it.text) }
    }

    @Test
    fun featuresDoNotDeclareFontFamilies() {
        features.assertFalse { it.text.contains("FontFamily(") }
    }
}
