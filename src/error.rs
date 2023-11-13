use std::fmt;

#[derive(Debug)]
pub enum ExcelScraperError {
    MissingTitle,
}

impl fmt::Display for ExcelScraperError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExcelScraperError::MissingTitle => write!(f, "Missing title field!"),
        }
    }
}
