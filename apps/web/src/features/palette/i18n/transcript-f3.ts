const en = {
  paletteF3: {
    mode: 'In transcripts',
    status: {
      idle: 'Type a word after >t to search every Claude Code and Codex transcript.',
      short: 'Type at least 2 characters.',
      searching: 'Searching, {done} of {total} sessions read',
      done: '{n} sessions read',
      capped: 'Showing the first matches. Add a word to narrow them.',
      timeout: 'Stopped after 1.5 s: {done} of {total} sessions read, newest first.',
      cancelled: 'Search stopped.',
      failed: 'Search failed. Try again.',
      offline: 'Not connected to Orrery core. Search runs again once it reconnects.',
    },
    empty: 'No transcript mentions "{q}".',
    kind: { text: 'Agent text', tool: 'Tool', file: 'File touched' },
    agent: { claude: 'Claude Code', codex: 'Codex' },
    open: 'Open chat',
    openEnd: 'Open chat at the end',
    resume: 'Resume',
    chatTitle: '{agent} session in {project}',
    chatSub: 'Matched turn from transcript search',
    close: 'Close',
    noResume: 'This session cannot be resumed here.',
  },
}

const vi: typeof en = {
  paletteF3: {
    mode: 'Trong transcript',
    status: {
      idle: 'Gõ từ khoá sau >t để tìm trong transcript của mọi session Claude Code và Codex.',
      short: 'Gõ ít nhất 2 ký tự.',
      searching: 'Đang tìm, đã đọc {done} trên {total} session',
      done: 'Đã đọc {n} session',
      capped: 'Đang hiện các kết quả đầu tiên. Gõ thêm từ để lọc hẹp.',
      timeout: 'Dừng sau 1,5 giây: đã đọc {done} trên {total} session, mới nhất trước.',
      cancelled: 'Đã dừng tìm.',
      failed: 'Tìm không thành công. Thử lại.',
      offline: 'Chưa kết nối Orrery core. Kết nối lại xong sẽ tìm tiếp.',
    },
    empty: 'Không transcript nào nhắc tới "{q}".',
    kind: { text: 'Lời agent', tool: 'Tool', file: 'File đã chạm' },
    agent: { claude: 'Claude Code', codex: 'Codex' },
    open: 'Mở chat',
    openEnd: 'Mở chat ở cuối',
    resume: 'Resume',
    chatTitle: 'Session {agent} trong {project}',
    chatSub: 'Lượt khớp từ tìm trong transcript',
    close: 'Đóng',
    noResume: 'Session này không resume được ở đây.',
  },
}

export default { en, vi }
