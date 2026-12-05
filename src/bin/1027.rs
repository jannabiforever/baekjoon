use std::collections::HashSet;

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

fn main() {
    let nums = {
        let mut buffer = String::new();
        std::io::stdin().read_line(&mut buffer).unwrap();
        std::io::stdin().read_line(&mut buffer).unwrap();
        buffer
            .split_ascii_whitespace()
            .filter_map(|v| str::parse::<usize>(v).ok())
            .collect::<Vec<_>>()
    };

    let primes = primes_under(2_000);
}
