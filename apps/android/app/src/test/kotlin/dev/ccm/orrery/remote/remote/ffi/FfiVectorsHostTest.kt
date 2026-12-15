package dev.ccm.orrery.remote.remote.ffi

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Test

class FfiVectorsHostTest {
    private val repo = File(System.getProperty("orrery.repo") ?: "../../..")

    @Test
    fun kotlinBindingMatchesRustVectorsOnTheHost() {
        val vectors = File(repo, "apps/core/crates/core-remote-proto/tests/vectors.json").readText()
        val push = File(repo, "apps/core/crates/ffi-remote/tests/push_seal_v2.json").readText()
        assertEquals(emptyList<String>(), FfiVectorSuite(vectors, push).runAll())
    }

    @Test
    fun protoVersionIsOne() {
        assertEquals(1, RemoteFfi().protoVersion())
    }
}
