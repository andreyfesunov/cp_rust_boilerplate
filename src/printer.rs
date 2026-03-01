use std::io::{BufWriter, Stdout};
use std::ops::{Deref, DerefMut};

pub struct Printer<'a>(&'a mut BufWriter<Stdout>);

impl<'a> Printer<'a> {
    pub fn new(buf_writer: &'a mut BufWriter<Stdout>) -> Printer<'a> {
        Printer(buf_writer)
    }
}

impl<'a> Deref for Printer<'a> {
    type Target = &'a mut BufWriter<Stdout>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> DerefMut for Printer<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
