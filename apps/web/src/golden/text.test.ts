import { describe, expect, it } from 'vitest'
import { fold, maskLog, maskSecrets } from './text'

describe('secret mask', () => {
  it('masks known token prefixes', () => {
    expect(maskSecrets('key sk-ant-abcdef1234567890 end', '', 'linux')).toBe('key [masked] end')
    expect(maskSecrets('ghp_abcdefghijklmnop1234 and gho_abcdefghijklmnopqrst', '', 'linux')).toBe('[masked] and [masked]')
    expect(maskSecrets('github_pat_abcdefghij_klmnop1234', '', 'linux')).toBe('[masked]')
    expect(maskSecrets('AKIAABCDEFGHIJKLMNOP end', '', 'linux')).toBe('[masked] end')
    expect(maskSecrets('xoxb-1234567890 xoxp-abc', '', 'linux')).toBe('[masked] xoxp-abc')
  })

  it('needs a word boundary before a token', () => {
    expect(maskSecrets('noghp_abcdefghijklmnop1234', '', 'linux')).toBe('noghp_abcdefghijklmnop1234')
    expect(maskSecrets('ask-abcdefgh1', '', 'linux')).toBe('ask-abcdefgh1')
    expect(maskSecrets('AKIAABCDEFGHIJKLMNOPQ', '', 'linux')).toBe('AKIAABCDEFGHIJKLMNOPQ')
  })

  it('masks key value secrets', () => {
    expect(maskSecrets('node vite --token=abcd1234secret', '/home/me', 'linux')).toBe('node vite --token=[masked]')
    expect(maskSecrets('api_key : abcd1 xx', '/h', 'linux')).toBe('api_key : [masked] xx')
    expect(maskSecrets('PASSWORD=hunter22', '/h', 'linux')).toBe('PASSWORD=[masked]')
    expect(maskSecrets('apikey=abcd api-key: wxyz', '/h', 'linux')).toBe('apikey=[masked] api-key: [masked]')
    expect(maskSecrets('token=abc', '/h', 'linux')).toBe('token=abc')
    expect(maskSecrets('secret = "quoted value"', '/h', 'linux')).toBe('secret = [masked] value"')
  })

  it('replaces the home folder', () => {
    expect(maskSecrets('/home/me/x and /home/me', '/home/me', 'linux')).toBe('~/x and ~')
    expect(maskSecrets('/Home/Me/x', '/home/me', 'darwin')).toBe('/Home/Me/x')
    expect(maskSecrets('/x', '/', 'linux')).toBe('/x')
    expect(maskSecrets('/x', '', 'linux')).toBe('/x')
  })

  it('replaces a windows home in every separator form', () => {
    expect(maskSecrets('c:\\users\\ME\\x and C:/Users/me/y and C:\\\\Users\\\\me\\\\z', 'C:\\Users\\me', 'win32')).toBe(
      '~\\x and ~/y and ~\\\\z',
    )
  })

  it('masks long opaque runs but keeps paths', () => {
    expect(maskSecrets('A'.repeat(33), '', 'linux')).toBe('[masked]')
    expect(maskSecrets('abcDEF123abcDEF123-abcDEF123abcDEF123', '', 'linux')).toBe('[masked]')
    expect(maskSecrets('/usr/local/lib/abcDEF123abcDEF123-abcDEF123abcDEF123', '', 'linux')).toBe(
      '/usr/local/lib/abcDEF123abcDEF123-abcDEF123abcDEF123',
    )
    expect(maskSecrets('lowercase-only-run-that-is-quite-long-indeed', '', 'linux')).toBe('lowercase-only-run-that-is-quite-long-indeed')
  })

  it('keeps unicode text around secrets', () => {
    expect(maskSecrets('Mật khẩu password=bímật123 ở /Users/an/dự-án', '/Users/an', 'darwin')).toBe('Mật khẩu password=[masked] ở ~/dự-án')
    expect(maskSecrets('', '/h', 'linux')).toBe('')
  })
})

describe('log masker', () => {
  it('keeps gradle task names and identifiers', () => {
    expect(maskLog('generateDebugUnitTestResourceValues12', '', 'linux')).toBe('generateDebugUnitTestResourceValues12')
    expect(maskLog('A'.repeat(40), '', 'linux')).toBe('A'.repeat(40))
    expect(maskLog('abcDEF123abcDEF123abcDEF123abcDEF123', '', 'linux')).toBe('[masked]')
  })

  it('masks only long mixed segments of dotted runs', () => {
    expect(maskLog('com.example.VeryLongQualifiedClassNameHere.Inner', '', 'linux')).toBe('com.example.VeryLongQualifiedClassNameHere.Inner')
    expect(maskLog('tok eyJhbGciOiJIUzI1NiJ9abcDEF123xyz.payload', '/Users/a', 'darwin')).toBe('tok [masked].payload')
  })

  it('masks tokens, key values and home in log lines', () => {
    expect(maskLog('/Users/a/app token: abcd1234 sk-abcdefgh12', '/Users/a', 'darwin')).toBe('~/app token: [masked] [masked]')
    expect(maskLog('C:\\Users\\A\\build ok', 'C:\\Users\\a', 'win32')).toBe('~\\build ok')
  })
})

describe('fold', () => {
  it('folds a precomposed sentence', () => {
    expect(fold('Đổi Ngôn Ngữ')).toBe('doi ngon ngu')
  })
  it('folds decomposed telex input', () => {
    expect(fold('Tiếng Việt'.normalize('NFD'))).toBe('tieng viet')
  })
  it('folds every a vowel', () => {
    expect(fold('aàáảãạ ăằắẳẵặ âầấẩẫậ')).toBe('aaaaaa aaaaaa aaaaaa')
  })
  it('folds every e vowel', () => {
    expect(fold('eèéẻẽẹ êềếểễệ')).toBe('eeeeee eeeeee')
  })
  it('folds every i vowel', () => {
    expect(fold('iìíỉĩị')).toBe('iiiiii')
  })
  it('folds every o vowel', () => {
    expect(fold('oòóỏõọ ôồốổỗộ ơờớởỡợ')).toBe('oooooo oooooo oooooo')
  })
  it('folds every u vowel', () => {
    expect(fold('uùúủũụ ưừứửữự')).toBe('uuuuuu uuuuuu')
  })
  it('folds every y vowel', () => {
    expect(fold('yỳýỷỹỵ')).toBe('yyyyyy')
  })
  it('folds upper case vowels', () => {
    expect(fold('ÀÁẢÃẠ ẰẮẲẴẶ ẦẤẨẪẬ ỀẾỂỄỆ ỒỐỔỖỘ ỜỚỞỠỢ ỪỨỬỮỰ ỲÝỶỸỴ')).toBe(
      'aaaaa aaaaa aaaaa eeeee ooooo ooooo uuuuu yyyyy',
    )
  })
  it('folds d with stroke in both cases', () => {
    expect(fold('Đà Nẵng đường')).toBe('da nang duong')
  })
  it('folds a place name', () => {
    expect(fold('Thành phố Hồ Chí Minh')).toBe('thanh pho ho chi minh')
  })
  it('folds a settings label', () => {
    expect(fold('Cài đặt giao diện')).toBe('cai dat giao dien')
  })
  it('folds a menu label', () => {
    expect(fold('Mở thư mục dự án')).toBe('mo thu muc du an')
  })
  it('folds a status label', () => {
    expect(fold('Đang chờ phản hồi')).toBe('dang cho phan hoi')
  })
  it('folds a mixed decomposed and precomposed string', () => {
    expect(fold(`${'Phiên'.normalize('NFD')} làm việc`)).toBe('phien lam viec')
  })
  it('drops stray combining marks', () => {
    expect(fold('a\u0301\u0323 \u0300x')).toBe('a x')
  })
  it('keeps digits and punctuation', () => {
    expect(fold('Bước 2: Kiểm tra (Lỗi #5)!')).toBe('buoc 2: kiem tra (loi #5)!')
  })
  it('folds a long sentence', () => {
    expect(fold('Không có phiên nào đang chạy trong dự án này')).toBe('khong co phien nao dang chay trong du an nay')
  })
  it('keeps plain ascii lower cased', () => {
    expect(fold('Open Settings')).toBe('open settings')
  })
  it('folds other scripts like the browser', () => {
    expect(fold('Ærøskøbing Straße Ångström ΟΔΟΣ ﬁ 한국 Ⅻ')).toBe('ærøskøbing straße angstrom οδος ﬁ 한국 ⅻ'.normalize('NFD'))
  })
})
