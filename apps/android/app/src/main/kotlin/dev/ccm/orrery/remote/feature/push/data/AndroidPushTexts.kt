package dev.ccm.orrery.remote.feature.push.data

import android.content.Context
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.push.domain.PushTexts

class AndroidPushTexts(private val context: Context) : PushTexts {
    private fun s(id: Int): String = context.getString(id)

    override fun fixed(kind: String): Pair<String, String> = when (kind) {
        "done" -> s(R.string.push_fixed_done_title) to s(R.string.push_fixed_done_body)
        "question" -> s(R.string.push_fixed_question_title) to s(R.string.push_fixed_question_body)
        "permission" -> s(R.string.push_fixed_permission_title) to s(R.string.push_fixed_permission_body)
        "error" -> s(R.string.push_fixed_error_title) to s(R.string.push_fixed_error_body)
        "running" -> s(R.string.push_fixed_running_title) to s(R.string.push_fixed_running_body)
        "open" -> s(R.string.push_fixed_open_title) to s(R.string.push_fixed_open_body)
        "apk" -> s(R.string.push_fixed_apk_title) to s(R.string.push_fixed_apk_body)
        "security" -> s(R.string.push_fixed_security_title) to s(R.string.push_fixed_security_body)
        "test" -> s(R.string.push_fixed_test_title) to s(R.string.push_fixed_test_body)
        "clash" -> s(R.string.push_fixed_clash_title) to s(R.string.push_fixed_clash_body)
        "crash" -> s(R.string.push_fixed_crash_title) to s(R.string.push_fixed_crash_body)
        else -> s(R.string.push_fixed_attention_title) to s(R.string.push_fixed_attention_body)
    }

    override fun titleWithMachine(machine: String, title: String): String = context.getString(R.string.push_title_with_machine, machine, title)

    override val channel: String get() = s(R.string.push_title)
    override val runningChannel: String get() = s(R.string.push_running_channel)
    override val quietChannel: String get() = s(R.string.sleep_quiet_channel)
    override val alertsChannel: String get() = s(R.string.push_alerts_channel)
    override val actionOpen: String get() = s(R.string.push_action_open)
    override val actionStop: String get() = s(R.string.push_action_stop)
    override val actionInstall: String get() = s(R.string.push_action_install)
    override val stoppedTitle: String get() = s(R.string.push_stopped_title)
    override val stoppedBody: String get() = s(R.string.push_stopped_body)
}
