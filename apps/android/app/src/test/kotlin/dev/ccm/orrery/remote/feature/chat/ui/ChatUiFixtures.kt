package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.feature.chat.data.ChatFeed
import dev.ccm.orrery.remote.feature.chat.data.READY
import dev.ccm.orrery.remote.feature.chat.domain.ai
import dev.ccm.orrery.remote.feature.chat.domain.filesItem
import dev.ccm.orrery.remote.feature.chat.domain.me
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.snapshotJson
import dev.ccm.orrery.remote.feature.chat.domain.sysItem
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.toolsItem
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.ChatLast
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val NOW = 1_800_000_000_000L

val MARKDOWN_FIXTURE: String = """
# Plan

Fix the **redirect** uri in `auth/google.ts`, then see [the docs](https://example.com).

- first item with _emphasis_
- second item

1. open the file
2. run the tests

> Keep the old flow behind a flag.

```kotlin
fun redirect(uri: String): String {
    return uri.trimEnd('/')
}
```

---

Done.
""".trimIndent()

fun helloOf(role: String = "full", chat: Boolean = true): JsonObject = buildJsonObject {
    put("role", role)
    if (chat) put("chat", 1)
}

fun sampleWorkspaceJson(): JsonObject = workspaceJson(
    listOf(
        tabJson(
            "t1",
            listOf(
                paneJson("a", title = "Refactor auth", rail = "working"),
                paneJson("b", title = "Fix tests", rail = "asked", menuQuestion = "Run **npm test** in the sandbox?"),
                paneJson("c", title = "Docs", agent = "codex", rail = "done"),
                paneJson("d", title = "dev", agent = null, rail = "idle"),
            ),
            project = "/w/alpha",
        ),
        tabJson("t2", listOf(paneJson("e", title = "alpha", rail = "failed")), project = "/w/beta"),
    ),
)

fun sampleSnapshot(): JsonObject = snapshotJson(
    terminals = listOf(
        buildJsonObject { put("id", "t-a"); put("lastActivityAt", "2027-01-15T08:00:00Z"); put("statusSince", "2027-01-15T07:58:00Z") },
        buildJsonObject { put("id", "t-b"); put("lastActivityAt", "2027-01-15T07:55:00Z") },
        buildJsonObject { put("id", "t-c"); put("lastActivityAt", "2027-01-15T06:00:00Z") },
        buildJsonObject { put("id", "t-d"); put("lastActivityAt", "2027-01-14T08:00:00Z") },
        buildJsonObject { put("id", "t-e"); put("lastActivityAt", "2027-01-13T08:00:00Z") },
    ),
    agents = listOf(
        buildJsonObject {
            put("terminalId", "t-a")
            put("role", "main")
            put("contextPct", 64)
            put("currentTool", "Edit")
            put("currentToolSummary", "auth/google.ts")
            put("currentToolStartedAt", "2027-01-15T08:00:00Z")
        },
    ),
)

fun chatViewOf(
    workspace: JsonObject? = sampleWorkspaceJson(),
    snapshot: JsonObject? = sampleSnapshot(),
    hello: JsonObject? = helloOf(),
    lasts: Map<String, ChatLast> = mapOf(
        "c" to ChatLast("c", "**Done.** Updated the docs and the `README`.", 1_800_000_000_000L - 3 * 3_600_000L),
        "e" to ChatLast("e", "Build failed: missing env", null),
    ),
): MachineView = MachineView(workspace = workspace, snapshot = snapshot, hello = hello, chatLast = lasts, updatedAt = 1_000L, stale = false)

fun feedOf(view: MachineView = chatViewOf(), link: LinkState = READY, name: String = "Mac mini"): ChatFeed = ChatFeed(name, link, view)

fun chatItems(): List<kotlinx.serialization.json.JsonElement> = listOf(
    me("m1", 10, "Please fix the redirect uri"),
    toolsItem("t1", 20),
    ai("a1", 30, MARKDOWN_FIXTURE),
    filesItem("f1", 31, "auth/google.ts", "test/auth.test.ts"),
    me("m2", 40, "Thanks, run the tests too"),
    sysItem("s1", 50, "stop"),
    ai("a2", 60, "All tests pass."),
)

fun chatContent(items: List<kotlinx.serialization.json.JsonElement> = chatItems(), paneKey: String = "a", older: Long? = null, view: MachineView = chatViewOf()): ChatContent {
    val log = dev.ccm.orrery.remote.feature.chat.domain.ChatLog(paneKey).addPage(
        dev.ccm.orrery.remote.feature.chat.domain.pageOf(dev.ccm.orrery.remote.feature.chat.domain.page(items, paneKey = paneKey, older = older)),
    )
    val ui = ChatUiBuilder(paneKey) { "x" }.build(feedOf(view), dev.ccm.orrery.remote.feature.chat.data.ChatReadState(log, loading = false))
    return (ui.body as dev.ccm.orrery.remote.core.kit.UiState.Content).value
}

fun homeUi(view: MachineView = chatViewOf(), query: String = ""): ChatHomeUi =
    ChatHomeBuilder { "x" }.build(ChatHomeInputs(feedOf(view), query, false))

val SWITCH_ROWS = listOf(
    dev.ccm.orrery.remote.feature.home.api.SwitchRow("m", "Mac mini", dev.ccm.orrery.remote.feature.chat.data.READY, 0, true),
    dev.ccm.orrery.remote.feature.home.api.SwitchRow("n", "Windows PC", LinkState(), 2, false),
)

class HomeTaps {
    val calls = mutableListOf<String>()

    fun nav() = ChatHomeNav(
        onOpen = { calls += "open:${it.paneKey}:${it.chat}" },
        onAdvancedNew = { calls += "advanced" },
        onSwitch = { calls += "switch:$it" },
        onStates = { calls += "states" },
        more = MoreActions(onWorkspace = { calls += "workspace" }, onSettings = { calls += "settings" }, onTools = { calls += "tools:$it" }),
    )
}
