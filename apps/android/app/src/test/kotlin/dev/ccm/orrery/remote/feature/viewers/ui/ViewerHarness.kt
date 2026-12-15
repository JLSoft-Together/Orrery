package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.arr
import dev.ccm.orrery.remote.feature.viewers.dirJson
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.fileJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.statusJson
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.TestScope
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

@OptIn(ExperimentalCoroutinesApi::class)
class ViewerHarness {
    val scheduler = TestCoroutineScheduler()
    val dispatcher = StandardTestDispatcher(scheduler)
    private val scope = TestScope(dispatcher)
    val source = FakeViewerSource(scope.backgroundScope)

    init {
        source.commands.on("fs.list") { f ->
            val dir = (f!!["dir"] as JsonPrimitive).content
            okReply(
                if (dir == ROOT) {
                    arr(dirJson("lib", "$ROOT\\lib", true), dirJson("build", "$ROOT\\build", true), dirJson("main.dart", "$ROOT\\main.dart", false), dirJson("README.md", "$ROOT\\README.md", false))
                } else {
                    arr(dirJson("a.dart", "$ROOT\\lib\\a.dart", false), dirJson("tab_page.dart", "$ROOT\\lib\\tab_page.dart", false))
                },
            )
        }
        source.commands.on("git.status") { okReply(statusJson(entryJson("lib/a.dart", ".", "M"), entryJson("main.dart", "?", "?", "untracked"))) }
        source.commands.on("fs.files") {
            okReply(buildJsonObject { put("files", arr(JsonPrimitive("lib/ui/tab_page.dart"), JsonPrimitive("lib/remote/protocol.dart"), JsonPrimitive("test/tab_test.dart"))); put("truncated", false) })
        }
        source.commands.on("fs.read") { okReply(fileJson(SAMPLE_DART)) }
    }

    fun explorer() = ExplorerViewModel("m", ROOT, source, work = dispatcher)

    fun file(line: Int? = null, path: String = "$ROOT\\main.dart") =
        FileViewModel("m", ROOT, path, line, source, work = dispatcher, now = { scheduler.currentTime })
}

val SAMPLE_DART = """
import 'dart:async';

class Orrery {
  final String name;
  Orrery(this.name);

  Future<void> start() async {
    // observe sessions
    const limit = 42;
    print('started ${'$'}name ${'$'}limit');
  }
}

void main() => Orrery('remote').start();
""".trimIndent()
