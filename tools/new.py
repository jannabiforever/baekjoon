import sys
from pathlib import Path

TEMPLATE = '''use baekjoon::io::{Scanner, writer};
use std::io::Write;

fn solve(sc: &mut Scanner, w: &mut impl Write) {
    todo!()
}

fn main() {
    solve(&mut Scanner::from_stdin(), &mut writer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let mut out = Vec::new();
        solve(&mut Scanner::from_reader("".as_bytes()), &mut out);
        assert_eq!(out, b"");
    }
}
'''

if len(sys.argv) != 2 or not sys.argv[1].isdecimal():
    sys.exit('usage: python3 -I tools/new.py <문제 번호>')
path = Path(__file__).resolve().parent.parent / 'src' / 'bin' / f'{sys.argv[1]}.rs'
if path.exists():
    sys.exit(f'{path} already exists')
path.write_text(TEMPLATE)
print(path)
