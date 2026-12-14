const en = {
  jobF6: {
    menu: { set: 'Assign job', edit: 'Change job', clear: 'Remove job' },
    title: 'Job',
    placeholder: 'Name, or PR / issue link',
    normalized: 'Saved as {label}',
    used: 'Used before',
    cancel: 'Cancel',
    save: 'Save',
    chip: 'Job: {label}',
    none: 'Unassigned',
    group: 'By job',
    progress: '{done}/{total} done',
    toastDone: '{job}: {n}/{n} done',
    awayDone: '{job}: {n} done',
    awayWaiting: '{job}: {n} waiting',
  },
}

const vi: typeof en = {
  jobF6: {
    menu: { set: 'Gắn việc', edit: 'Sửa việc', clear: 'Bỏ gắn việc' },
    title: 'Việc',
    placeholder: 'Tên việc, hoặc link PR / issue',
    normalized: 'Sẽ lưu là {label}',
    used: 'Đã dùng',
    cancel: 'Hủy',
    save: 'Lưu',
    chip: 'Việc: {label}',
    none: 'Chưa gắn',
    group: 'Theo việc',
    progress: '{done}/{total} xong',
    toastDone: '{job}: {n}/{n} xong',
    awayDone: '{job}: {n} xong',
    awayWaiting: '{job}: {n} chờ',
  },
}

export default { en, vi }
