const en = {
  sessionChipV121: {
    label: 'Session context and cost',
    ok: 'Light',
    warn: 'Heavy',
    over: 'Very heavy',
    title: '{level}: {parts}',
    context: 'Context {n}',
    cost: 'Cost {n}',
    detailTitle: 'Session load',
    detailContext: 'Context: {tokens} tokens (measured from the latest reply), warning at {limit}',
    detailCost: 'Cost: {cost} reported by Claude Code status line, warning at {limit}',
    detailCostNone: 'Cost: no reported figure for this session',
    detailHint: 'When it is heavy, compact or hand off to a fresh session.',
    close: 'Close',
    settingCostWarn: 'Session cost warning',
    settingCostWarnHint: 'The pane chip turns yellow at 70% of this cost and red at 100%, using the cost Claude Code reports. 0 turns the cost colour off.',
  },
}

const vi = {
  sessionChipV121: {
    label: 'Context và chi phí phiên',
    ok: 'Nhẹ',
    warn: 'Nặng',
    over: 'Rất nặng',
    title: '{level}: {parts}',
    context: 'Context {n}',
    cost: 'Chi phí {n}',
    detailTitle: 'Tải của phiên',
    detailContext: 'Context: {tokens} token (đo từ reply mới nhất), cảnh báo ở {limit}',
    detailCost: 'Chi phí: {cost} do status line của Claude Code báo, cảnh báo ở {limit}',
    detailCostNone: 'Chi phí: phiên này chưa có số được báo',
    detailHint: 'Khi nặng, nên compact hoặc bàn giao sang phiên mới.',
    close: 'Đóng',
    settingCostWarn: 'Cảnh báo chi phí phiên',
    settingCostWarnHint: 'Chip trên pane chuyển vàng ở 70% mức này và đỏ ở 100%, theo chi phí Claude Code báo. 0 là tắt màu theo chi phí.',
  },
}

export default { en, vi }
