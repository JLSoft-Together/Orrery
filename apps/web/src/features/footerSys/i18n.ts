const en = {
  footerSys: {
    label: 'This computer',
    cpu: 'CPU',
    ram: 'RAM',
    cpuTip: 'CPU {pct}%, {threads} threads',
    ramTip: 'RAM {used} / {total} GB',
    high: 'High',
    slot: 'Agents',
    slotTip: 'Working agents / slots this computer can run:\n{detail}',
    aria: 'CPU, RAM and agent slots of this computer, open Resources',
    setting: 'Show CPU and RAM in the footer',
    settingHint: 'Shows how busy this computer is (CPU and RAM) at the right of the footer, sampled every 3 seconds while Orrery is visible. Yellow from 70%, red from 90%. While agents work it also shows how many of the slots they use. Display only, nothing is stopped.',
  },
}

const vi: typeof en = {
  footerSys: {
    label: 'Máy này',
    cpu: 'CPU',
    ram: 'RAM',
    cpuTip: 'CPU {pct}%, {threads} luồng',
    ramTip: 'RAM {used} / {total} GB',
    high: 'Cao',
    slot: 'Agent',
    slotTip: 'Agent đang chạy / slot máy chịu được:\n{detail}',
    aria: 'CPU, RAM và slot agent của máy này, mở Tài nguyên',
    setting: 'Hiện CPU / RAM ở footer',
    settingHint: 'Hiện mức tải của máy (CPU và RAM) ở bên phải footer, lấy mẫu mỗi 3 giây khi Orrery đang hiện. Từ 70% đổi màu vàng, từ 90% màu đỏ. Khi có agent đang chạy thì hiện thêm số slot đã dùng. Chỉ hiển thị, không dừng gì.',
  },
}

export default { en, vi }
