const en = {
  interruptedF5: {
    banner: '1 pane was cut off | {n} panes were cut off',
    bannerHint: 'Orrery closed unexpectedly. Review what was running and reopen it.',
    review: 'Review',
    dismiss: 'Dismiss',
    title: 'Previous session',
    intro: 'Orrery closed unexpectedly at {time}. Pick the panes to reopen; resume commands are typed in for you and never sent.',
    introNoTime: 'Orrery closed unexpectedly. Pick the panes to reopen; resume commands are typed in for you and never sent.',
    all: 'All',
    none: 'None',
    reopen: 'Reopen {n}',
    reopenNone: 'Reopen',
    skip: 'Skip',
    close: 'Close',
    resumes: 'Types {cmd}, you press Enter',
    noSession: 'No session id: reopens the project only',
    tail: 'Last lines',
    noTail: 'No output was saved',
    home: 'Home',
    pane: 'Pane {name}',
  },
}

const vi = {
  interruptedF5: {
    banner: '{n} pane bị ngắt',
    bannerHint: 'Orrery đã đóng bất thường. Xem lại các pane đang chạy và mở lại.',
    review: 'Xem lại',
    dismiss: 'Bỏ qua',
    title: 'Phiên trước',
    intro: 'Orrery đã đóng bất thường lúc {time}. Chọn pane cần mở lại; lệnh resume chỉ được điền sẵn, không tự gửi.',
    introNoTime: 'Orrery đã đóng bất thường. Chọn pane cần mở lại; lệnh resume chỉ được điền sẵn, không tự gửi.',
    all: 'Tất cả',
    none: 'Bỏ chọn',
    reopen: 'Mở lại {n}',
    reopenNone: 'Mở lại',
    skip: 'Bỏ qua',
    close: 'Đóng',
    resumes: 'Điền {cmd}, bạn tự bấm Enter',
    noSession: 'Không có session id: chỉ mở lại project',
    tail: '20 dòng cuối',
    noTail: 'Chưa lưu được output',
    home: 'Thư mục home',
    pane: 'Pane {name}',
  },
}

export default { en, vi }
