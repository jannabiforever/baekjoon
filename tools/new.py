#!/usr/bin/env python3
import html, re, sys, urllib.error, urllib.request
from pathlib import Path

TEMPLATE = '''use baekjoon::io::{Scanner, writer};
use std::io::Write;

fn solve(sc: &mut Scanner, w: &mut impl Write) {
    todo!()
}

fn main() {
    solve(&mut Scanner::from_stdin(), &mut writer());
}

'''
PRE = re.compile(r'<pre class="sampledata" id="sample-(input|output)-(\d+)">(.*?)</pre>', re.S)

def fetch(pid):
    req = urllib.request.Request(f'https://acmicpc.net/problem/{pid}', headers={'User-Agent': 'baekjoon-tools/0.1 (local script)'})
    with urllib.request.urlopen(req, timeout=10) as r:
        return r.read().decode('utf-8')

def samples(page):
    found = {}
    for kind, n, body in PRE.findall(page):
        found.setdefault(int(n), {})[kind] = html.unescape(body).replace('\r\n', '\n')
    return [(found[n]['input'], found[n]['output']) for n in sorted(found) if {'input', 'output'} <= found[n].keys()]

def rust_str(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n').replace('\t', '\\t') + '"'

def test_block(pairs):
    tests = ''.join(f'''
    #[test]
    fn sample_{i}() {{
        let mut out = Vec::new();
        solve(&mut Scanner::from_reader({rust_str(inp)}.as_bytes()), &mut out);
        assert_eq!(out, {rust_str(exp)}.as_bytes());
    }}
''' for i, (inp, exp) in enumerate(pairs, 1))
    return '#[cfg(test)]\nmod tests {\n    use super::*;\n' + tests + '}\n'

assert rust_str('a"\\\n') == '"a\\"\\\\\\n"'
assert samples('<pre class="sampledata" id="sample-input-1">1 2\r\n</pre><pre class="sampledata" id="sample-output-1">3&lt;\n</pre>') == [('1 2\n', '3<\n')]

if len(sys.argv) != 2 or not sys.argv[1].isdecimal():
    sys.exit('usage: tools/new.py <문제 번호>')
path = Path(__file__).resolve().parent.parent / 'src' / 'bin' / f'{sys.argv[1]}.rs'
if path.exists():
    sys.exit(f'{path} already exists')
try:
    pairs, reason = samples(fetch(sys.argv[1])), '예제 없음'
except (urllib.error.URLError, TimeoutError, UnicodeDecodeError) as e:
    pairs, reason = [], e
path.write_text(TEMPLATE + test_block(pairs or [('', '')]))
print(path)
if pairs:
    print(f'예제 {len(pairs)}개를 테스트로 넣었습니다')
else:
    print(f'예제를 가져오지 못해 빈 테스트를 만들었습니다: {reason}', file=sys.stderr)
