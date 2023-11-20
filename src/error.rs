use std::fmt;

use log::error;

#[derive(Debug)]
pub enum ExcelScraperError {
    MissingTitle,
    UnableToSearchExcelFile,
}

impl fmt::Display for ExcelScraperError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExcelScraperError::MissingTitle => {
                error!("Missing title field!");
                write!(f, "Missing title field!")
            }
            ExcelScraperError::UnableToSearchExcelFile => {
                error!("Unable to search excel file");
                write!(f, "Unable to search excel file")
            }
        }
    }
}
