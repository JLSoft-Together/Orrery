const en = {
  v117pr: {
    prompt: 'Fix failing check "{job}". Log (last {n} lines, secrets masked):',
    send: 'Send log to agent',
    sending: 'Reading the log',
    sendTitle: 'Put the failing log in an agent prompt. Nothing is submitted.',
    review: 'Review with Codex',
    reviewFailed: 'Could not open a pane for the Codex review.',
  },
}

const vi = {
  v117pr: {
    prompt: 'Sửa check đang fail "{job}". Log ({n} dòng cuối, đã che secret):',
    send: 'Gửi log cho agent',
    sending: 'Đang đọc log',
    sendTitle: 'Điền log lỗi vào prompt của agent. Không tự gửi.',
    review: 'Review bằng Codex',
    reviewFailed: 'Không mở được pane cho Codex review.',
  },
}

export default { en, vi }
