use baekjoon::io::{Scanner, writer};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Pos(u16, u16);

impl Pos {
    fn new(pos: (u16, u16)) -> Self {
        Pos(pos.0, pos.1)
    }

    fn dist(&self, other: &Self) -> u16 {
        self.0.abs_diff(other.0) + self.1.abs_diff(other.1)
    }
}

struct Input {
    villages: Vec<Pos>,
    max_twin_cnt: usize,
    min_twin_dist: u16,
}

fn read(sc: &mut Scanner) -> Input {
    let n = sc.token::<usize>();

    Input {
        villages: (0..n)
            .map(|_| (sc.token::<u16>(), sc.token::<u16>()))
            .map(Pos::new)
            .collect(),
        max_twin_cnt: sc.token::<usize>(),
        min_twin_dist: sc.token::<u16>(),
    }
}

fn solve<W: std::io::Write>(sc: &mut Scanner, w: &mut W) {
    let input = read(sc);
    let size = 1usize << (2 * input.villages.len());
    let mut dp = vec![(-1i32, 0i32); size];
    dp[0] = (0, 0);

    for (udx, vdx, w) in input.villages.iter().enumerate().flat_map(|(udx, u)| {
        input
            .villages
            .iter()
            .enumerate()
            .filter(move |(vdx, v)| udx > *vdx && u.dist(v) >= input.min_twin_dist)
            .map(move |(vdx, v)| (udx, vdx, u.dist(v)))
    }) {
        for s in (0..size).rev() {
            let (cnt, sum) = dp[s];
            if cnt < 0 {
                continue;
            }
            let du = (s >> (2 * udx)) & 3;
            let dv = (s >> (2 * vdx)) & 3;
            if du >= input.max_twin_cnt || dv >= input.max_twin_cnt {
                continue;
            }
            let t = s + (1 << (2 * udx)) + (1 << (2 * vdx));
            let cand = (cnt + 1, sum + w as i32);
            if cand.0 > dp[t].0 || (cand.0 == dp[t].0 && cand.1 < dp[t].1) {
                dp[t] = cand;
            }
        }
    }

    let (max_twin_villages, total_dist_sum) = dp
        .iter()
        .max_by_key(|(cnt, dist)| (cnt, std::cmp::Reverse(dist)))
        .unwrap();
    writeln!(w, "{} {}", max_twin_villages, total_dist_sum).unwrap();
}

fn main() {
    solve(&mut Scanner::from_stdin(), &mut writer());
}
