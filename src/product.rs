pub struct Product<T> {
    inner: Vec<Box<dyn Iterator<Item = T>>>,
    next_idx: usize,
}

impl<T> Product<T> {
    pub fn new(inner: Vec<Box<dyn Iterator<Item = T>>>) -> Self {
        Self { inner, next_idx: 0 }
    }
}

impl<T> Iterator for Product<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.inner.get_mut(self.next_idx).and_then(|v| v.next());
        self.next_idx = (self.next_idx + 1) % self.inner.len();
        result
    }
}
