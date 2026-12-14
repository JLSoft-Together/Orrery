const en = {
  railV92: {
    agents: 'With agents',
    opened: 'Open',
    recent: 'Recent',
    running: '{n} running',
    waiting: '{n} waiting',
    ago: {
      now: 'now',
      minutes: '{n}m',
      hours: '{n}h',
      yesterday: 'yesterday',
      days: '{n}d',
    },
    agoTitle: 'Last activity {when}',
    finished: 'Done',
    finishedOpen: 'Show {n} finished sessions',
    finishedClose: 'Hide {n} finished sessions',
    finishedHint: 'Idle, branch already merged',
    foldSetting: 'Tuck away merged sessions',
    foldSettingHint: 'Idle sessions whose branch is merged go into a collapsed Done group at the end of the rail. Nothing is closed.',
  },
}

const vi = {
  railV92: {
    agents: 'Đang có agent',
    opened: 'Đang mở',
    recent: 'Gần đây',
    running: '{n} chạy',
    waiting: '{n} chờ',
    ago: {
      now: 'vừa xong',
      minutes: '{n} phút',
      hours: '{n} giờ',
      yesterday: 'hôm qua',
      days: '{n} ngày',
    },
    agoTitle: 'Hoạt động gần nhất {when}',
    finished: 'Đã xong',
    finishedOpen: 'Hiện {n} session đã xong',
    finishedClose: 'Ẩn {n} session đã xong',
    finishedHint: 'Đang rảnh, branch đã merge',
    foldSetting: 'Gom session đã merge',
    foldSettingHint: 'Session rảnh mà branch đã merge được gom vào nhóm Đã xong thu gọn ở cuối rail. Không đóng gì cả.',
  },
}

export default { en, vi }
