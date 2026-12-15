package dev.ccm.orrery.remote.core.i18n

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

class StringsParityTest {
    private val res = listOf(File("src/main/res"), File("app/src/main/res")).first { it.isDirectory }

    private fun load(folder: String): Map<String, List<String>> {
        val out = LinkedHashMap<String, List<String>>()
        val files = File(res, folder).listFiles { f -> f.name.startsWith("strings") && f.name.endsWith(".xml") }.orEmpty()
        val builder = DocumentBuilderFactory.newInstance().newDocumentBuilder()
        for (file in files.sortedBy { it.name }) {
            val root = builder.parse(file).documentElement
            val nodes = root.childNodes
            for (i in 0 until nodes.length) {
                val node = nodes.item(i) as? Element ?: continue
                val name = node.getAttribute("name")
                val texts = when (node.tagName) {
                    "string" -> listOf(node.textContent)
                    "plurals" -> {
                        val items = node.getElementsByTagName("item")
                        (0 until items.length).map { (items.item(it) as Element) }.filter { it.getAttribute("quantity") == "other" }.map { it.textContent }
                    }
                    else -> continue
                }
                assertTrue("duplicate $folder/$name", out.put(name, texts) == null)
            }
        }
        return out
    }

    private fun specs(texts: List<String>): List<String> =
        texts.flatMap { Regex("%(\\d+\\$)?[sdf]").findAll(it).map { m -> m.value }.toList() }.sorted()

    @Test
    fun englishAndVietnameseHaveTheSameKeys() {
        val en = load("values")
        val vi = load("values-vi")
        assertEquals(en.keys - vi.keys, emptySet<String>())
        assertEquals(vi.keys - en.keys, emptySet<String>())
        assertTrue(en.size >= 849)
    }

    @Test
    fun placeholdersMatch() {
        val en = load("values")
        val vi = load("values-vi")
        val bad = en.filter { (name, texts) -> !name.endsWith("_zero") && specs(texts) != specs(vi[name].orEmpty()) }.keys
        assertEquals(emptySet<String>(), bad)
    }

    @Test
    fun everyPluralHasOtherInBothLocales() {
        for (folder in listOf("values", "values-vi")) {
            val missing = pluralsWithoutOther(folder)
            assertEquals("$folder plurals without other", emptyList<String>(), missing)
        }
    }

    private fun pluralsWithoutOther(folder: String): List<String> {
        val builder = DocumentBuilderFactory.newInstance().newDocumentBuilder()
        val missing = mutableListOf<String>()
        for (file in File(res, folder).listFiles { f -> f.name.startsWith("strings") && f.name.endsWith(".xml") }.orEmpty().sortedBy { it.name }) {
            val plurals = builder.parse(file).documentElement.getElementsByTagName("plurals")
            for (i in 0 until plurals.length) {
                val el = plurals.item(i) as Element
                val items = el.getElementsByTagName("item")
                val hasOther = (0 until items.length).any { (items.item(it) as Element).getAttribute("quantity") == "other" }
                if (!hasOther) missing += el.getAttribute("name")
            }
        }
        return missing
    }
}
