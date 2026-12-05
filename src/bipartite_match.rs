pub struct BipartiteMatcher<L, R, M> {
    left: Vec<L>,
    right: Vec<R>,
    matcher: M,

    /// memo[j] := Some(i) if left[i] - right[j] is assigned, else None
    memo: Vec<Option<usize>>,
}

impl<L, R, M> BipartiteMatcher<L, R, M> {
    pub fn new(left: Vec<L>, right: Vec<R>, matcher: M) -> Self {
        let right_len = right.len();
        Self {
            left,
            right,
            matcher,
            memo: vec![None; right_len],
        }
    }
}

impl<L, R, M> BipartiteMatcher<L, R, M>
where
    M: Fn(&L, &R) -> bool,
{
    /// Maximum matching by Kuhn's algorithm, O(|left| * |left| * |right|) matcher calls.
    pub fn max_match(mut self) -> Vec<(L, R)> {
        for i in 0..self.left.len() {
            self.dfs(i, &mut vec![false; self.right.len()]);
        }

        let mut left: Vec<Option<L>> = self.left.into_iter().map(Some).collect();
        self.right
            .into_iter()
            .zip(self.memo)
            .filter_map(|(r, i)| Some((left[i?].take()?, r)))
            .collect()
    }

    /// Tries to assign left[i], re-routing already assigned lefts along an augmenting path.
    fn dfs(&mut self, i: usize, visited: &mut [bool]) -> bool {
        for j in 0..self.right.len() {
            if visited[j] || !(self.matcher)(&self.left[i], &self.right[j]) {
                continue;
            }
            visited[j] = true;
            let free = match self.memo[j] {
                None => true,
                Some(k) => self.dfs(k, visited),
            };
            if free {
                self.memo[j] = Some(i);
                return true;
            }
        }
        false
    }

    /// Returns Some(true) if self.left[i] does match with self.right[j],
    /// None if out of bounds
    pub fn check_match(&self, i: usize, j: usize) -> Option<bool> {
        self.left
            .get(i)
            .zip(self.right.get(j))
            .map(|(l, r)| (self.matcher)(l, r))
    }
}

impl<L, R> BipartiteMatcher<L, R, std::collections::HashSet<(L, R)>> {}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(left: Vec<u32>, right: Vec<u32>, edges: &[(u32, u32)]) -> usize {
        let matched =
            BipartiteMatcher::new(left, right, |l: &u32, r: &u32| edges.contains(&(*l, *r)))
                .max_match();
        let mut ls: Vec<_> = matched.iter().map(|p| p.0).collect();
        let mut rs: Vec<_> = matched.iter().map(|p| p.1).collect();
        ls.sort();
        ls.dedup();
        rs.sort();
        rs.dedup();
        assert!(matched.iter().all(|p| edges.contains(p)));
        assert!(
            ls.len() == matched.len() && rs.len() == matched.len(),
            "a vertex is matched twice"
        );
        matched.len()
    }

    #[test]
    fn max_match() {
        // greedy takes 1-10 first, so 2 only fits after re-routing 1 to 11
        assert_eq!(
            size(vec![1, 2], vec![10, 11], &[(1, 10), (1, 11), (2, 10)]),
            2
        );
        // 1, 2, 3 all compete for 10
        assert_eq!(
            size(
                vec![1, 2, 3],
                vec![10, 11],
                &[(1, 10), (2, 10), (3, 10), (3, 11)]
            ),
            2
        );
        assert_eq!(size(vec![1, 2], vec![10], &[]), 0);
        assert_eq!(size(vec![], vec![], &[]), 0);
    }
}
