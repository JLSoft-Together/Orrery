const S = (en, vi, ph) => ({ en, vi, ph })

export const RL = {
  roleViewOnly: S('This phone is view only', 'Máy này chỉ cho xem'),
  roleNeedFull: S('Needs Full access on the computer', 'Cần quyền full trên máy tính'),
  roleNeedFullShell: S('Messages starting with ! need Full access on the computer', 'Tin bắt đầu bằng ! cần quyền full trên máy tính'),
  roleNoChat: S('Needs Chat access on the computer', 'Cần quyền chat trên máy tính'),
  pushAlertsChannel: S('Alerts', 'Cảnh báo'),
  pushFixedClashTitle: S('Files touched across projects', 'Đụng file xuyên project'),
  pushFixedClashBody: S('Two projects edited the same file. Open Orrery on the computer.', 'Hai project vừa sửa cùng một file. Mở Orrery trên máy tính.'),
  pushFixedCrashTitle: S('App crashed on a test device', 'App bị crash trên máy test'),
  pushFixedCrashBody: S('Open Orrery to see the crash.', 'Mở Orrery để xem crash.'),
}
