package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class JsonPatchTest {
    private fun doc(): JsonObject = Json.parseToJsonElement(
        """{"rev":1,"tabs":[{"key":"a","name":"one","panes":[{"key":"p1"}]},{"key":"b","panes":[]}],"a/b":1,"x~y":2}""",
    ).jsonObject

    private fun ops(text: String): JsonArray = Json.parseToJsonElement(text).jsonArray

    private fun ok(result: PatchResult): JsonObject = ((result as PatchResult.Ok).value as JsonObject)

    private fun JsonElement.at(vararg path: Any): JsonElement? {
        var node: JsonElement? = this
        for (p in path) node = if (p is Int) (node as JsonArray)[p] else (node as JsonObject)[p as String]
        return node
    }

    @Test
    fun replaceAddAndRemoveOnObjectsAndArrays() {
        val result = ok(
            JsonPatch.apply(
                doc(),
                ops(
                    """[{"op":"replace","path":"/tabs/0/name","value":"two"},
                    {"op":"add","path":"/tabs/0/panes/-","value":{"key":"p2"}},
                    {"op":"add","path":"/tabs/1/panes/0","value":{"key":"p3"}},
                    {"op":"remove","path":"/tabs/0/panes/0"},
                    {"op":"add","path":"/closedCount","value":3}]""",
                ),
            ),
        )
        assertEquals(JsonPrimitive("two"), result.at("tabs", 0, "name"))
        assertEquals(listOf(JsonPrimitive("p2")), (result.at("tabs", 0, "panes") as JsonArray).map { it.at("key") })
        assertEquals(JsonPrimitive("p3"), result.at("tabs", 1, "panes", 0, "key"))
        assertEquals(JsonPrimitive(3), result["closedCount"])
    }

    @Test
    fun pointerEscapesAreHonoured() {
        val result = ok(
            JsonPatch.apply(
                doc(),
                ops("""[{"op":"replace","path":"/a~1b","value":10},{"op":"replace","path":"/x~0y","value":20}]"""),
            ),
        )
        assertEquals(JsonPrimitive(10), result["a/b"])
        assertEquals(JsonPrimitive(20), result["x~y"])
    }

    @Test
    fun theInputDocumentIsNeverMutatedAndUntouchedBranchesAreShared() {
        val original = doc()
        val result = ok(JsonPatch.apply(original, ops("""[{"op":"replace","path":"/tabs/0/name","value":"z"}]""")))
        assertEquals(2, (original["tabs"] as JsonArray).size)
        assertEquals(JsonPrimitive("one"), original.at("tabs", 0, "name"))
        assertSame(original.at("tabs", 1), result.at("tabs", 1))
        assertSame(original.at("tabs", 0, "panes"), result.at("tabs", 0, "panes"))
    }

    @Test
    fun invalidOperationsFail() {
        val bad = listOf(
            """{"op":"remove","path":"/missing"}""",
            """{"op":"replace","path":"/nope","value":1}""",
            """{"op":"remove","path":"/tabs/9"}""",
            """{"op":"add","path":"/tabs/9","value":1}""",
            """{"op":"add","path":"/tabs/x","value":1}""",
            """{"op":"move","path":"/rev/x","from":"/rev"}""",
            """{"op":"move","path":"/rev"}""",
            """{"op":"nope","path":"/rev"}""",
            """{"op":"add","path":"no-slash","value":1}""",
            """{"op":"replace","path":"/rev/deeper/er","value":1}""",
            """{"op":"remove","path":""}""",
            """{"op":"test","path":"/rev","value":2}""",
            """{"op":"copy","path":"/c","from":"/missing"}""",
            """"not an op"""",
            """{"path":"/rev"}""",
        )
        for (op in bad) {
            assertTrue(op, JsonPatch.apply(doc(), ops("[$op]")) is PatchResult.Failed)
        }
    }

    @Test
    fun moveCopyAndTest() {
        val result = ok(
            JsonPatch.apply(
                doc(),
                ops(
                    """[{"op":"test","path":"/tabs/0/name","value":"one"},
                    {"op":"copy","from":"/tabs/0/panes/0","path":"/tabs/1/panes/-"},
                    {"op":"move","from":"/tabs/1","path":"/tabs/0"},
                    {"op":"move","from":"/rev","path":"/rev"},
                    {"op":"move","from":"/x~0y","path":"/moved"}]""",
                ),
            ),
        )
        assertEquals(JsonPrimitive("b"), result.at("tabs", 0, "key"))
        assertEquals(JsonPrimitive("p1"), result.at("tabs", 0, "panes", 0, "key"))
        assertEquals(JsonPrimitive("a"), result.at("tabs", 1, "key"))
        assertEquals(JsonPrimitive(2), result["moved"])
        assertEquals(null, result["x~y"])
        assertEquals(JsonPrimitive(1), result["rev"])
    }

    @Test
    fun rootOpsReplaceTheDocument() {
        val result = JsonPatch.apply(doc(), ops("""[{"op":"replace","path":"","value":{"k":1}}]"""))
        assertEquals(Json.parseToJsonElement("""{"k":1}"""), (result as PatchResult.Ok).value)
    }
}
