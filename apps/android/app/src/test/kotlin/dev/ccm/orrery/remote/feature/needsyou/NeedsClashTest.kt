package dev.ccm.orrery.remote.feature.needsyou

import dev.ccm.orrery.remote.feature.needsyou.domain.clashArgs
import org.junit.Assert.assertEquals
import org.junit.Test

class NeedsClashTest {
    @Test
    fun clashUsesFileAndPeerFromThePane() {
        val item = need("c", reason = "clash").copy(file = "lib/main.dart", peer = "api")
        assertEquals(listOf("main.dart", "api"), clashArgs(item))
    }

    @Test
    fun missingFieldsFallBackToQuestionMark() {
        assertEquals(listOf("?", "?"), clashArgs(need("c", reason = "clash")))
    }
}
