use std::fmt;

#[derive(Debug)]
pub enum ExcelScraperError {
    MissingTitle,
    UnableToSearchExcelFile,
}

impl fmt::Display for ExcelScraperError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExcelScraperError::MissingTitle => write!(f, "Missing title field!"),
            ExcelScraperError::UnableToSearchExcelFile => write!(f, "Unable to search excel file"),
        }
    }
}
