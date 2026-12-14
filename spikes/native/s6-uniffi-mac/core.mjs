import { execFileSync } from 'node:child_process';
import { mkdirSync, copyFileSync, readdirSync, rmSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const rust = join(root, 'rust');
const profile = process.argv.includes('--debug') ? 'debug' : 'qa';
const jobs = process.env.JIN_MAX_THREADS || '4';
const gen = join(root, 'gen');

const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, stdio: 'inherit' });

const cargoArgs = ['build', '-j', jobs, '--lib'];
if (profile === 'qa') cargoArgs.push('--profile', 'qa');
run('cargo', cargoArgs, rust);

const outDir = join(rust, 'target', profile);
const lib = join(outDir, 'libs6ffi.dylib');
const raw = join(gen, 'raw');
rmSync(raw, { recursive: true, force: true });
mkdirSync(raw, { recursive: true });
run('cargo', ['run', '-j', jobs, '--bin', 'uniffi-bindgen', '--', 'generate', '--library', lib, '--language', 'swift', '--out-dir', raw], rust);

const swiftDir = join(gen, 'swift');
const incDir = join(gen, 'include');
const libDir = join(gen, 'lib');
for (const d of [swiftDir, incDir, libDir]) {
  rmSync(d, { recursive: true, force: true });
  mkdirSync(d, { recursive: true });
}
for (const f of readdirSync(raw)) {
  if (f.endsWith('.swift')) copyFileSync(join(raw, f), join(swiftDir, f));
  else if (f.endsWith('.h')) copyFileSync(join(raw, f), join(incDir, f));
  else if (f.endsWith('.modulemap')) copyFileSync(join(raw, f), join(incDir, 'module.modulemap'));
}
copyFileSync(join(outDir, 'libs6ffi.a'), join(libDir, 'libs6ffi.a'));
if (!existsSync(join(incDir, 'module.modulemap'))) {
  console.error('[s6] modulemap missing');
  process.exit(1);
}
console.log(`[s6] core ready profile=${profile}`);
