use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub trait Input {
    fn lines(&self) -> impl Iterator<Item = Box<str>>;
    fn split_delimeter(&self, delimeter: &'static char) -> impl Iterator<Item = Box<str>> {
        self.lines()
            .map(|l| {
                l.split(*delimeter)
                    .map(|e| String::into_boxed_str(e.to_owned()))
                    .collect::<Vec<_>>()
            })
            .flatten()
    }
}

pub struct FileInput<'a>(&'a str);
impl<'a> FileInput<'a> {
    pub fn new(file: &'a str) -> Self {
        Self(file)
    }
}
impl<'a> Input for FileInput<'a> {
    fn lines(&self) -> impl Iterator<Item = Box<str>> {
        BufReader::new(File::open(self.0).expect("Could not open input file"))
            .lines()
            .map(|l| l.unwrap())
            .map(String::into_boxed_str)
    }
}
