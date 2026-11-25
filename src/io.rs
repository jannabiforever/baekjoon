use std::fmt::Debug;
use std::io::{BufWriter, Read, StdoutLock};
use std::str::{FromStr, from_utf8};

pub struct Scanner {
    buf: Vec<u8>,
    pos: usize,
}

impl Scanner {
    pub fn from_reader(mut r: impl Read) -> Self {
        let mut buf = Vec::new();
        r.read_to_end(&mut buf).unwrap();
        Self { buf, pos: 0 }
    }

    pub fn from_stdin() -> Self {
        Self::from_reader(std::io::stdin())
    }

    pub fn token<T: FromStr>(&mut self) -> T
    where
        T::Err: Debug,
    {
        while self.pos < self.buf.len() && self.buf[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        let start = self.pos;
        while self.pos < self.buf.len() && !self.buf[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        from_utf8(&self.buf[start..self.pos])
            .unwrap()
            .parse()
            .unwrap()
    }
}

pub fn writer() -> BufWriter<StdoutLock<'static>> {
    BufWriter::new(std::io::stdout().lock())
}
