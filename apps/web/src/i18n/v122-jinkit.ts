const en = {
  jinKit: {
    lib: {
      filled: 'Typed the lib show command for {id}. Press Enter to run it.',
    },
    glossary: {
      count: '{n} banned word in {files} file | {n} banned words in {files} files',
      hint: 'Words from the jin glossary found in added lines. Suggestions only.',
      list: 'Banned words found',
    },
  },
  projectSets: {
    title: 'Project sets',
    open: 'Open all',
    remove: 'Delete set',
    opening: 'Opening the set',
    detached: 'detached',
    noGit: 'git not readable',
    layout: 'Layout for {name}',
    layoutDefault: 'Start layout',
    suggest: {
      title: 'Save as a set?',
      body: '{a} and {b} were opened together on {n} day | {a} and {b} were opened together on {n} days',
      save: 'Save as set',
      dismiss: 'Not now',
    },
    state: {
      clean: 'clean',
      dirty: '{n} change | {n} changes',
      behind: '{n} behind | {n} behind',
    },
  },
}

const vi = {
  jinKit: {
    lib: {
      filled: 'Đã gõ sẵn lệnh lib show cho {id}. Bấm Enter để chạy.',
    },
    glossary: {
      count: '{n} từ cấm trong {files} file | {n} từ cấm trong {files} file',
      hint: 'Từ trong glossary của jin còn trong các dòng thêm mới. Chỉ gợi ý.',
      list: 'Từ cấm tìm thấy',
    },
  },
  projectSets: {
    title: 'Bộ project',
    open: 'Mở tất cả',
    remove: 'Xoá bộ',
    opening: 'Đang mở bộ',
    detached: 'detached',
    noGit: 'không đọc được git',
    layout: 'Layout cho {name}',
    layoutDefault: 'Layout khởi động',
    suggest: {
      title: 'Lưu thành bộ?',
      body: '{a} và {b} được mở cùng nhau trong {n} ngày | {a} và {b} được mở cùng nhau trong {n} ngày',
      save: 'Lưu thành bộ',
      dismiss: 'Để sau',
    },
    state: {
      clean: 'sạch',
      dirty: '{n} thay đổi | {n} thay đổi',
      behind: 'sau {n} commit | sau {n} commit',
    },
  },
}

export default { en, vi }
