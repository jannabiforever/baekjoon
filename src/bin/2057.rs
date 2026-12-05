use baekjoon::io::{Scanner, writer};
use std::io::Write;

fn solve(sc: &mut Scanner, w: &mut impl Write) {
    let mut n = sc.token::<u64>();
    // 팩토리얼을 1개 이상 써야 하므로 0은 만들 수 없다.
    let possible = n != 0 && {
        for x in (0..=20).rev() {
            let fac = factorial(x);
            if n >= fac {
                n -= fac
            }
        }
        n == 0
    };

    writeln!(w, "{}", if possible { "YES" } else { "NO" }).unwrap()
}

fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

fn main() {
    solve(&mut Scanner::from_stdin(), &mut writer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_1() {
        let mut out = Vec::new();
        solve(&mut Scanner::from_reader("5\n".as_bytes()), &mut out);
        assert_eq!(out, "NO\n".as_bytes());
    }

    #[test]
    fn edge_cases() {
        for (input, want) in [
            ("0\n", "NO\n"),
            ("1\n", "YES\n"),
            ("2\n", "YES\n"),
            ("4\n", "YES\n"),
            ("1000000000000000000\n", "NO\n"),
        ] {
            let mut out = Vec::new();
            solve(&mut Scanner::from_reader(input.as_bytes()), &mut out);
            assert_eq!(out, want.as_bytes(), "input {input}");
        }
    }
}
