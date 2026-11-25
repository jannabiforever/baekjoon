use baekjoon::io::{Scanner, writer};

fn solve<W: std::io::Write>(sc: &mut Scanner, w: &mut W) {
    let a: i64 = sc.token();
    let b: i64 = sc.token();
    writeln!(w, "{}", a + b).unwrap();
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
        solve(&mut Scanner::from_reader("1 2".as_bytes()), &mut out);
        assert_eq!(out, b"3\n");
    }
}
