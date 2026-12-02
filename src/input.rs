use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub trait Input {
    fn lines(self) -> impl Iterator<Item = Box<str>>;
    fn chars(self) -> impl Iterator<Item = char>
    where
        Self: Sized,
    {
        self.lines().flat_map(|l| l.chars().collect::<Vec<_>>())
    }
    fn split_delimeter(self, delimeter: &'static char) -> impl Iterator<Item = Box<str>>
    where
        Self: Sized,
    {
        self.lines().flat_map(|l| {
            l.split(*delimeter)
                .map(|e| String::into_boxed_str(e.to_owned()))
                .collect::<Vec<_>>()
        })
    }
}

pub struct FileInput(Box<str>);
impl FileInput {
    pub fn new(file: &str) -> Self {
        Self(file.into())
    }
}
impl Input for FileInput {
    fn lines(self) -> impl Iterator<Item = Box<str>> {
        BufReader::new(File::open(&*self.0).expect("Could not open input file"))
            .lines()
            .map(|l| l.unwrap())
            .map(String::into_boxed_str)
    }
}

pub struct StrInput(Vec<Box<str>>);
impl From<FileInput> for StrInput {
    fn from(input: FileInput) -> Self {
        Self(input.lines().collect())
    }
}
impl Input for StrInput {
    fn lines(self) -> impl Iterator<Item = Box<str>> {
        self.0.into_iter()
    }
}
