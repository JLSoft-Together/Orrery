package dev.ccm.orrery.remote.arch

import com.lemonappdev.konsist.api.Konsist
import com.lemonappdev.konsist.api.verify.assertFalse
import com.lemonappdev.konsist.api.verify.assertTrue
import org.junit.Test

class LayerRulesTest {
    private val root = "dev.ccm.orrery.remote"
    private val files = Konsist.scopeFromProduction().files

    private fun featureOf(packageName: String): String? =
        packageName.removePrefix("$root.feature.").takeIf { packageName.startsWith("$root.feature.") }?.substringBefore('.')

    private fun layerOf(packageName: String): String? =
        featureOf(packageName)?.let { f -> packageName.removePrefix("$root.feature.$f.").substringBefore('.') }

    private fun pureLayerImportsAndroid(layer: String) {
        files.filter { layerOf(it.packagee?.name.orEmpty()) == layer }
            .assertFalse { file -> file.imports.any { it.name.startsWith("android.") || it.name.startsWith("androidx.") } }
    }

    @Test
    fun domainDoesNotImportAndroid() = pureLayerImportsAndroid("domain")

    @Test
    fun engineDoesNotImportAndroid() = pureLayerImportsAndroid("engine")

    @Test
    fun featuresOnlyTouchOtherFeaturesThroughApi() {
        files.filter { featureOf(it.packagee?.name.orEmpty()) != null }.assertTrue { file ->
            val own = featureOf(file.packagee!!.name)
            file.imports.none { imp ->
                val other = featureOf(imp.name)
                other != null && other != own && layerOf(imp.name) != "api"
            }
        }
    }

    @Test
    fun coreDoesNotImportFeatureInternals() {
        val wiring = listOf("$root.core.nav", "$root.core.di")
        files.filter { f -> f.packagee?.name.orEmpty().let { p -> p.startsWith("$root.core.") && wiring.none { p.startsWith(it) } } }
            .assertFalse { file -> file.imports.any { it.name.startsWith("$root.feature.") } }
    }

    @Test
    fun filesStayUnderFourHundredLines() {
        files.assertTrue { it.text.lines().size <= 400 }
    }
}
