const en = {
  fileHover: {
    title: 'Preview of {name}',
    line: 'line {n}',
    loading: 'Loading',
    open: 'Open',
    diff: 'View diff',
    copy: 'Copy path',
    pill: { modified: 'Modified, not committed', new: 'New file', clean: 'Clean' },
    unavailable: {
      secret: 'Preview unavailable: secret file',
      tooLarge: 'Preview unavailable: file too large',
      other: 'Preview unavailable',
    },
  },
}

const vi: typeof en = {
  fileHover: {
    title: 'Xem trước {name}',
    line: 'dòng {n}',
    loading: 'Đang tải',
    open: 'Mở',
    diff: 'Xem diff',
    copy: 'Copy đường dẫn',
    pill: { modified: 'Đã sửa, chưa commit', new: 'File mới', clean: 'Sạch' },
    unavailable: {
      secret: 'Không xem trước được: file bí mật',
      tooLarge: 'Không xem trước được: file quá lớn',
      other: 'Không xem trước được',
    },
  },
}

export default { en, vi }
