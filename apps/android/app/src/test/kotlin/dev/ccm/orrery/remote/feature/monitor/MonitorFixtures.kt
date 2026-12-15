package dev.ccm.orrery.remote.feature.monitor

import java.time.Instant
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject

val NOW: Long = Instant.parse("2026-12-15T10:00:00Z").toEpochMilli()

private fun ago(minutes: Long, seconds: Long = 0): String = Instant.ofEpochMilli(NOW - minutes * 60_000 - seconds * 1000).toString()

fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

fun scenarioSnapshot(): JsonObject = json(
    """
    {
      "modelNames": {"opus": "Opus 4.7"},
      "terminals": [
        {"id":"t-a","title":"Dựng mockup UI mobile","status":"working","provider":"claude","gitBranch":"feat/v97-mobile","cwd":"C:\\work\\claude-code-monitor","statusSince":"${ago(2, 14)}"},
        {"id":"t-b","title":"Sửa lỗi pty.overflow","status":"waiting","provider":"codex","gitBranch":"fix/pty-overflow","cwd":"C:\\work\\claude-code-monitor","waitingFor":"Xin chạy: npm test -w @ccm/collector","statusSince":"${ago(6)}"},
        {"id":"t-c","title":"Refactor AdsGate","status":"working","provider":"claude","gitBranch":"main","cwd":"C:\\work\\ads","statusSince":"${ago(11)}"},
        {"id":"t-d","title":"npm run dev","status":"idle","provider":"shell","gitBranch":"feat/v97-mobile","cwd":"C:\\work\\claude-code-monitor","statusSince":"${ago(41)}"},
        {"id":"t-e","title":"Review PR #482","status":"idle","provider":"codex","gitBranch":"review/pr-482","cwd":"C:\\work\\claude-code-monitor","statusSince":"${ago(60)}"}
      ],
      "agents": [
        {"id":"a1","terminalId":"t-a","role":"main","status":"working","model":"opus","currentTool":"Edit","currentToolSummary":"docs/design/index.html","contextPct":54,"totalTokens":182000},
        {"id":"a2","terminalId":"t-a","role":"subagent","parentId":"a1","status":"working","name":"Dựng khung điện thoại","currentTool":"Write","startedAt":"${ago(2)}"},
        {"id":"a3","terminalId":"t-a","role":"subagent","parentId":"a1","status":"done","name":"Đọc token themes.css","startedAt":"${ago(4)}","completedAt":"${ago(3)}"},
        {"id":"b1","terminalId":"t-b","role":"main","status":"waiting"},
        {"id":"c1","terminalId":"t-c","role":"main","status":"working"},
        {"id":"c-s0","terminalId":"t-c","role":"subagent","parentId":"c1","status":"working","name":"sub 0"},
        {"id":"c-s1","terminalId":"t-c","role":"subagent","parentId":"c1","status":"working","name":"sub 1"},
        {"id":"c-s2","terminalId":"t-c","role":"subagent","parentId":"c1","status":"working","name":"sub 2"}
      ],
      "activity": [
        {"id":"e1","terminalId":"t-a","kind":"terminal.started","at":"${ago(30)}"},
        {"id":"e2","terminalId":"t-a","kind":"tool.started","at":"${ago(5)}","data":{"tool":"Edit","error":""}},
        {"id":"e3","terminalId":"t-b","kind":"terminal.status","at":"${ago(6)}","data":{"to":"waiting","waitingFor":"npm test"}},
        {"id":"e4","terminalId":"t-a","kind":"agent.started","at":"${ago(2)}","data":{"agentType":"Explore","description":"Dựng khung điện thoại"}},
        {"id":"e5","terminalId":"t-a","kind":"tool.failed","at":"${ago(1)}","data":{"tool":"Bash","error":"exit 1"}}
      ]
    }
    """.trimIndent(),
)
