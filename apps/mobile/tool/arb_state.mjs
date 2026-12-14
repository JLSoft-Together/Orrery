const S = (en, vi, ph) => ({ en, vi, ph })

export const MS = {
  msTitle: S('Machine status', 'Trạng thái các máy'),
  msNoMachines: S('No paired machine.', 'Chưa ghép máy nào.'),
  msNoProjects: S('No project open on this machine.', 'Máy này chưa mở project nào.'),
  msAhead: S('{count} commits ahead', '{count} commit chưa push', { count: 'int' }),
  msBehind: S('{count} commits behind', '{count} commit chưa pull', { count: 'int' }),
  msHandoffLine: S('{name}, {time} ago', '{name}, {time} trước', { name: 'String', time: 'String' }),
  msPipeline: S('Pipeline: {count} phases left', 'Pipeline còn {count} phase', { count: 'int' }),
  msOpenHandoff: S('Open handoff on this machine', 'Mở handoff trên máy này'),
  msNeedFull: S('Needs Full access for this phone.', 'Cần quyền Toàn quyền cho điện thoại này.'),
  msPickPane: S('Pick a pane', 'Chọn pane'),
  msPrefilled: S('Filled in on the computer. Press Enter there to run.', 'Đã điền sẵn trên máy, bấm Enter trên máy để chạy.'),
  apkViaWifi: S('Via Wi-Fi', 'Qua Wi-Fi'),
  apkViaRelay: S('Via relay', 'Qua relay'),
  apkVersionLine: S('Version {v}', 'Phiên bản {v}', { v: 'String' }),
  apkErrRelay: S('Could not reach the computer through the relay. Try again.', 'Không nối được máy tính qua relay. Thử lại.'),
}
