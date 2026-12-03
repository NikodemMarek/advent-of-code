pub trait Input<'a> {
    fn blob(&'a self) -> &'a str;
    fn lines(&'a self) -> impl Iterator<Item = &'a str> {
        self.blob().lines()
    }
    fn chars(&'a self) -> impl Iterator<Item = char> {
        self.blob().chars().filter(|c| *c != '\n')
    }
    fn split_delimeter(&'a self, delimeter: &'static char) -> impl Iterator<Item = Box<str>> {
        self.lines().flat_map(|l| {
            l.split(*delimeter)
                .map(|e| String::into_boxed_str(e.to_owned()))
                .collect::<Vec<_>>()
        })
    }
}

pub struct FileInput(Box<str>);
impl FileInput {
    pub fn new(file_path: &str) -> Result<Self, std::io::Error> {
        Ok(Self(std::fs::read_to_string(file_path)?.into_boxed_str()))
    }
}
impl<'a> Input<'a> for FileInput {
    fn blob(&'a self) -> &'a str {
        &self.0
    }
}

#[derive(Clone)]
pub struct StrInput<'a>(&'a str);
impl<'a> StrInput<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self(input)
    }
}
impl<'a> From<&'a FileInput> for StrInput<'a> {
    fn from(input: &'a FileInput) -> Self {
        Self(input.blob())
    }
}
impl<'a> Input<'a> for StrInput<'a> {
    fn blob(&'a self) -> &'a str {
        self.0
    }
}
