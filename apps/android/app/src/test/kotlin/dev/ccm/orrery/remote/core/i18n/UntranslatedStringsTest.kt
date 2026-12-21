package dev.ccm.orrery.remote.core.i18n

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import org.w3c.dom.Element

class UntranslatedStringsTest {
    private val res = listOf(File("src/main/res"), File("app/src/main/res")).first { it.isDirectory }

    private val sameAsEnglish = setOf(
        "app_name", "app_title", "link_lan", "link_relay", "link_offline", "mission_control", "inbox", "compact", "answer_esc",
        "pick_project", "shell", "push_fixed_test_title", "nav_workspace", "v_context_pct", "v_viewer_menu", "v_explorer",
        "v_changes", "v_git_log", "v_run", "v_stage", "v_unstage", "v_detached_head", "v_commit_message", "v_commit", "v_branches",
        "v_commit_detail", "v_local_branches", "v_remote_branches", "v_tags", "v_fetch", "v_push_action", "v_push_title",
        "v_run_config", "v_run_hot_reload", "run_log_title", "ws_title", "settings_app_name", "act_tool", "chat_pane_actions",
        "chat_session", "chat_verb_web", "chat_verb_agent", "chat_context", "away_compact", "share_pane", "share_offline",
        "home_section_offline", "qd_online", "qd_emulator", "qd_log", "tile_label", "settings_role_chat",
    )

    private fun load(folder: String): Map<String, String> {
        val out = LinkedHashMap<String, String>()
        val builder = DocumentBuilderFactory.newInstance().newDocumentBuilder()
        for (file in File(res, folder).listFiles { f -> f.name.startsWith("strings") && f.name.endsWith(".xml") }.orEmpty().sortedBy { it.name }) {
            val nodes = builder.parse(file).documentElement.childNodes
            for (i in 0 until nodes.length) {
                val node = nodes.item(i) as? Element ?: continue
                if (node.tagName == "string") out[node.getAttribute("name")] = node.textContent
            }
        }
        return out
    }

    @Test
    fun vietnameseDiffersFromEnglishUnlessKnownLoanword() {
        val en = load("values")
        val vi = load("values-vi")
        val letters = Regex("[A-Za-z]{3,}")
        val spec = Regex("%\\d?\\$?[sdf]|\\\\.")
        val same = en.filter { (k, v) -> vi[k] == v && letters.containsMatchIn(v.replace(spec, "")) }.keys
        assertEquals(emptySet<String>(), same - sameAsEnglish)
    }
}
