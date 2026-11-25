import re
import shutil
import subprocess
import sys
from pathlib import Path

if len(sys.argv) != 2:
    sys.exit('usage: python3 -I tools/bundle.py <id>')
bin_id = sys.argv[1]
root = Path(__file__).resolve().parent.parent
# BOJ compiles with rustc 1.90.0 (checked 2026-11-24 at https://help.acmicpc.net/language/info/all).
JUDGE_TOOLCHAIN = '1.90'
MOD = re.compile(r'^(\s*)(pub(?:\([^)]*\))?\s+)?mod\s+(\w+);\s*$', re.M)


def inline(path):
    def repl(m):
        indent, vis, name = m.group(1), m.group(2) or '', m.group(3)
        base = path.parent if path.name in ('lib.rs', 'mod.rs') else path.parent / path.stem
        child = next((c for c in (base / f'{name}.rs', base / name / 'mod.rs') if c.exists()), None)
        if child is None:
            return m.group(0)
        return f'{indent}{vis}mod {name} {{\n{inline(child)}\n{indent}}}'
    return MOD.sub(repl, path.read_text())


lib = inline(root / 'src' / 'lib.rs')
assert '#[macro_export]' not in lib, 'shortcut: #[macro_export] in the lib is not supported. The macro lands at the crate root of Main.rs, so `use baekjoon::<name>;` in the bin fails (E0432). Strip those import lines from the bin here when the first macro is added.'
main = (root / 'src' / 'bin' / f'{bin_id}.rs').read_text()
src = f'{main.rstrip()}\n\n#[allow(dead_code)]\nmod baekjoon {{\n{lib}\n}}\n'
leftover = MOD.search(src)
assert leftover is None, f'unresolved module: {leftover and leftover.group(3)}'

out = Path('target') / 'bundle' / bin_id
(root / out).mkdir(parents=True, exist_ok=True)
(root / out / 'Main.rs').write_text(src)
r = subprocess.run(['rustup', 'run', JUDGE_TOOLCHAIN, 'rustc', '--edition', '2024', '-O', '-o', out / 'Main', out / 'Main.rs'], cwd=root, capture_output=True, text=True)
sys.stderr.write(r.stderr)
if r.returncode:
    sys.exit(1)

sample = b'' if sys.stdin.isatty() else sys.stdin.buffer.read()
if sample:
    subprocess.run([root / out / 'Main'], input=sample)

copied = shutil.which('pbcopy') is not None
if copied:
    subprocess.run(['pbcopy'], input=(root / out / 'Main.rs').read_bytes())
print(f'{root / out / "Main.rs"} ({"copied to clipboard" if copied else "not copied"})')
