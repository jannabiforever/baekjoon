#!/usr/bin/env python3
import re
import shutil
import subprocess
import sys
from pathlib import Path

if len(sys.argv) != 2:
    sys.exit('usage: tools/bundle.py <id>')
bin_id = sys.argv[1]
root = Path(__file__).resolve().parent.parent
# BOJ compiles with rustc 1.90.0 (checked 2026-11-24 at https://help.acmicpc.net/language/info/all).
JUDGE_TOOLCHAIN = '1.90'
CFG_TEST = re.compile(r'^[ \t]*#\[cfg\(test\)\]\s*mod\s+\w+\s*\{', re.M)
MOD = re.compile(r'^(\s*)(pub(?:\([^)]*\))?\s+)?mod\s+(\w+);\s*$', re.M)


def child(path, name):
    base = path.parent if path.name in ('lib.rs', 'mod.rs') else path.parent / path.stem
    return next((c for c in (base / f'{name}.rs', base / name / 'mod.rs') if c.exists()), None)


def inline(path, keep=None):
    def repl(m):
        indent, vis, name = m.group(1), m.group(2) or '', m.group(3)
        c = child(path, name)
        if c is None:
            return m.group(0)
        if keep is not None and name not in keep:
            return ''
        return f'{indent}{vis}mod {name} {{\n{inline(c)}\n{indent}}}'
    return MOD.sub(repl, path.read_text())


lib_path = root / 'src' / 'lib.rs'
main = (root / 'src' / 'bin' / f'{bin_id}.rs').read_text()

# Tree-shaking: keep only the top-level lib modules reachable from the bin.
# shortcut: module granularity and regex matching, so it may keep too much (harmless) and a glob like `use baekjoon::*` keeps too little (rustc below fails loudly). Go item-level only if the 소스 길이 limit ever bites.
bodies = {m.group(3): inline(c) for m in MOD.finditer(lib_path.read_text()) if (c := child(lib_path, m.group(3)))}
PATH = r'\b(?:baekjoon|crate|super)::(?:\{[^;]*?)?'


def refs(text, prefix):
    return {n for n in bodies if re.search(prefix + rf'\b{n}\b', text)}


keep = refs(main, PATH) | refs(MOD.sub('', lib_path.read_text()), '')
todo = list(keep)
while todo:
    new = refs(bodies[todo.pop()], PATH) - keep
    keep |= new
    todo += new

lib = inline(lib_path, keep).strip()
assert '#[macro_export]' not in lib, 'shortcut: #[macro_export] in the lib is not supported. The macro lands at the crate root of Main.rs, so `use baekjoon::<name>;` in the bin fails (E0432). Strip those import lines from the bin here when the first macro is added.'


def strip_tests(src):
    # shortcut: counts raw braces, so an unbalanced `{` or `}` inside a string/char literal of a test module cuts at the wrong place (rustc below then fails). Use a real lexer if that ever happens.
    while m := CFG_TEST.search(src):
        depth, i = 1, m.end()
        while depth:
            depth += {'{': 1, '}': -1}.get(src[i], 0)
            i += 1
        src = src[:m.start()].rstrip() + '\n' + src[i:].lstrip('\n')
    return src


assert strip_tests('fn a() {}\n\n#[cfg(test)]\nmod tests {\n    fn t() { assert!(true, "{}", 1); }\n}\nfn b() {}\n') == 'fn a() {}\nfn b() {}\n'
src = strip_tests(f'{main.rstrip()}\n\n#[allow(dead_code)]\nmod baekjoon {{\n{lib}\n}}\n')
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
