use baekjoon::bipartite_match::BipartiteMatcher;
use baekjoon::io::{Scanner, writer};
use std::collections::HashSet;
use std::io::Write;

fn primes_under(max: usize) -> HashSet<usize> {
    let mut sieves = vec![true; max + 1];
    let mut primes = HashSet::new();
    sieves[0] = false;
    sieves[1] = false;

    for i in 2..=max {
        if sieves[i] {
            primes.insert(i);
            for imul in (i * i..=max).step_by(i) {
                sieves[imul] = false;
            }
        }
    }

    primes
}

fn solve(sc: &mut Scanner, w: &mut impl Write) {
    let n = sc.token::<usize>();
    let nums: Vec<usize> = (0..n).map(|_| sc.token()).collect();
    let primes = primes_under(2_000);
    let is_pair = |a: &usize, b: &usize| primes.contains(&(a + b));

    let first = nums[0];
    let (same, other): (Vec<usize>, Vec<usize>) =
        nums[1..].iter().partition(|&&x| x % 2 == first % 2);

    let mut answers: Vec<usize> = other
        .iter()
        .copied()
        .filter(|&partner| {
            let rest = other.iter().copied().filter(|&x| x != partner).collect();
            is_pair(&first, &partner)
                && BipartiteMatcher::new(same.clone(), rest, is_pair)
                    .max_match()
                    .len()
                    == n / 2 - 1
        })
        .collect();
    answers.sort();

    if answers.is_empty() {
        writeln!(w, "-1").unwrap();
    } else {
        let line: Vec<String> = answers.iter().map(usize::to_string).collect();
        writeln!(w, "{}", line.join(" ")).unwrap();
    }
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
        solve(
            &mut Scanner::from_reader("6\n1 4 7 10 11 12\n".as_bytes()),
            &mut out,
        );
        assert_eq!(out, "4 10\n".as_bytes());
    }

    #[test]
    fn sample_2() {
        let mut out = Vec::new();
        solve(
            &mut Scanner::from_reader("6\n11 1 4 7 10 12\n".as_bytes()),
            &mut out,
        );
        assert_eq!(out, "12\n".as_bytes());
    }

    #[test]
    fn sample_3() {
        let mut out = Vec::new();
        solve(
            &mut Scanner::from_reader("4\n8 9 1 14\n".as_bytes()),
            &mut out,
        );
        assert_eq!(out, "-1\n".as_bytes());
    }

    #[test]
    fn sample_4() {
        let mut out = Vec::new();
        solve(
            &mut Scanner::from_reader("8\n34 39 32 4 9 35 14 17\n".as_bytes()),
            &mut out,
        );
        assert_eq!(out, "9 39\n".as_bytes());
    }

    #[test]
    fn sample_5() {
        let mut out = Vec::new();
        solve(&mut Scanner::from_reader("20\n941 902 873 841 948 851 945 854 815 898 806 826 976 878 861 919 926 901 875 864\n".as_bytes()), &mut out);
        assert_eq!(out, "806 926\n".as_bytes());
    }
}
