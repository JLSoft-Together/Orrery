const en = {
  freqCmd: {
    title: 'Frequent',
    label: 'Frequent commands in this project',
    chipTitle: 'Fill the line with: {cmd}\nShift+click runs it. Right-click to pin or hide',
    chipLabel: '{cmd}, used {n} times, click fills the line, Shift+click runs it',
    menuLabel: 'Frequent command actions',
    pin: 'Pin',
    unpin: 'Unpin',
    hide: 'Hide',
    showHidden: 'Show {n} hidden command | Show {n} hidden commands',
    restore: 'Show {n} hidden command | Show {n} hidden commands',
    setting: 'Show frequent commands',
    settingHint: 'A strip under shell terminals with the commands you run most in this project. Click fills the line without Enter; Shift+click runs it at the prompt. Lines that look like secrets are skipped.',
  },
}

const vi: typeof en = {
  freqCmd: {
    title: 'Hay dùng',
    label: 'Lệnh hay dùng trong project này',
    chipTitle: 'Điền vào dòng lệnh: {cmd}\nShift+bấm để chạy. Chuột phải để ghim hoặc ẩn',
    chipLabel: '{cmd}, đã dùng {n} lần, bấm để điền vào dòng lệnh, Shift+bấm để chạy',
    menuLabel: 'Thao tác lệnh hay dùng',
    pin: 'Ghim',
    unpin: 'Bỏ ghim',
    hide: 'Ẩn',
    showHidden: 'Hiện {n} lệnh đã ẩn | Hiện {n} lệnh đã ẩn',
    restore: 'Hiện lại {n} lệnh đã ẩn | Hiện lại {n} lệnh đã ẩn',
    setting: 'Hiện lệnh hay dùng',
    settingHint: 'Dải dưới terminal shell, gồm các lệnh bạn chạy nhiều nhất trong project này. Bấm để điền vào dòng lệnh, không Enter; Shift+bấm để chạy khi đang ở dấu nhắc. Dòng có dấu hiệu bí mật bị bỏ qua.',
  },
}

export default { en, vi }
