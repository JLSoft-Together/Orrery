import { spawnSync } from 'node:child_process'
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { randomBytes } from 'node:crypto'
import { fileURLToPath } from 'node:url'

export const CN = 'Orrery Self Signed'
export const DAYS = 7300

export function parseArgs(argv) {
  const out = { out: path.join(os.homedir(), '.orrery-signing'), cn: CN, check: false, force: false, importLogin: false }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a === '--check') out.check = true
    else if (a === '--force') out.force = true
    else if (a === '--import-login') out.importLogin = true
    else if (a === '--out') out.out = path.resolve(argv[++i])
    else if (a === '--cn') out.cn = argv[++i]
  }
  return out
}

export function opensslConfig(cn) {
  return [
    '[req]',
    'distinguished_name = dn',
    'x509_extensions = ext',
    'prompt = no',
    '[dn]',
    `CN = ${cn}`,
    '[ext]',
    'basicConstraints = critical,CA:false',
    'keyUsage = critical,digitalSignature',
    'extendedKeyUsage = critical,codeSigning',
    'subjectKeyIdentifier = hash',
    '',
  ].join('\n')
}

function sh(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', ...opts })
  if (r.status !== 0) {
    console.error(`mac-sign-cert: ${cmd} ${args[0]} failed\n${r.stderr || r.stdout}`)
    process.exit(1)
  }
  return r.stdout
}

function paths(dir) {
  return { dir, p12: path.join(dir, 'orrery-sign.p12'), pass: path.join(dir, 'orrery-sign.pass'), b64: path.join(dir, 'orrery-sign.p12.base64') }
}

function check(dir) {
  const p = paths(dir)
  console.log(`dir: ${p.dir}`)
  console.log(`p12: ${existsSync(p.p12) ? 'yes' : 'no'}`)
  console.log(`password file: ${existsSync(p.pass) ? 'yes' : 'no'}`)
  const r = spawnSync('security', ['find-identity', '-v', '-p', 'codesigning'], { encoding: 'utf8' })
  const hit = (r.stdout || '').split('\n').filter((l) => l.includes(CN))
  console.log(`login keychain identity: ${hit.length ? hit[0].trim() : 'no'}`)
  process.exit(existsSync(p.p12) ? 0 : 1)
}

function create(opts) {
  const p = paths(opts.out)
  if (existsSync(p.p12) && !opts.force) {
    console.error(`mac-sign-cert: ${p.p12} exists, use --force to replace (a new cert changes the designated requirement: Keychain asks again once)`)
    process.exit(1)
  }
  mkdirSync(p.dir, { recursive: true, mode: 0o700 })
  chmodSync(p.dir, 0o700)
  const tmp = mkdtempSync(path.join(os.tmpdir(), 'orrery-cert-'))
  try {
    const cnf = path.join(tmp, 'openssl.cnf')
    const key = path.join(tmp, 'key.pem')
    const crt = path.join(tmp, 'cert.pem')
    writeFileSync(cnf, opensslConfig(opts.cn))
    sh('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-sha256', '-days', String(DAYS), '-keyout', key, '-out', crt, '-config', cnf])
    const password = randomBytes(24).toString('base64url')
    sh('openssl', ['pkcs12', '-export', '-inkey', key, '-in', crt, '-name', opts.cn, '-certpbe', 'PBE-SHA1-3DES', '-keypbe', 'PBE-SHA1-3DES', '-macalg', 'sha1', '-passout', `pass:${password}`, '-out', p.p12])
    writeFileSync(p.pass, password, { mode: 0o600 })
    writeFileSync(p.b64, readFileSync(p.p12).toString('base64'), { mode: 0o600 })
    chmodSync(p.p12, 0o600)
    chmodSync(p.pass, 0o600)
    chmodSync(p.b64, 0o600)
  } finally {
    rmSync(tmp, { recursive: true, force: true })
  }
  console.log(`created ${p.p12}, ${p.pass}, ${p.b64} (mode 0600, valid ${DAYS} days, CN "${opts.cn}")`)
  if (opts.importLogin) {
    const kc = path.join(os.homedir(), 'Library', 'Keychains', 'login.keychain-db')
    sh('security', ['import', p.p12, '-k', kc, '-P', readFileSync(p.pass, 'utf8'), '-T', '/usr/bin/codesign'])
    console.log('imported into login keychain; local builds: export ORRERY_MAC_SIGN_IDENTITY="' + opts.cn + '"')
  }
  console.log('')
  console.log('Add 2 GitHub secrets (repo Settings > Secrets and variables > Actions), or with gh:')
  console.log(`  gh secret set MAC_SIGN_P12_BASE64 < ${p.b64}`)
  console.log(`  gh secret set MAC_SIGN_P12_PASSWORD < ${p.pass}`)
  console.log('Optional local build: node scripts/mac-sign-cert.mjs --import-login')
  console.log('Back up the .p12 and .pass files: losing them means a new cert and one more Keychain prompt.')
}

function main() {
  const opts = parseArgs(process.argv.slice(2))
  if (opts.check) check(opts.out)
  else create(opts)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main()
