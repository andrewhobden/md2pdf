use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Pdf(String),
    Layout(String),
    Image(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {}", e),
            Error::Pdf(msg) => write!(f, "PDF generation error: {}", msg),
            Error::Layout(msg) => write!(f, "Layout error: {}", msg),
            Error::Image(msg) => write!(f, "Image error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
