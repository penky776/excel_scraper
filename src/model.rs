use axum::response::IntoResponse;
use calamine::{open_workbook, DataType, Range, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::error::ExcelScraperError;

// #[derive(Deserialize, Serialize, Clone)]
// pub struct ExcelData<T> {
//     pub dir_path: String,
//     pub data: Vec<T>,
// }

#[derive(Deserialize)]
pub struct ExcelData {
    #[serde(rename = "data")]
    pub data: Vec<String>,
    pub dir_path: String,
}

pub fn search_excel_file(find_rows: Vec<Vec<String>>, path: String) -> impl IntoResponse {
    let mut excel: Xlsx<_> = open_workbook(&path).unwrap();

    if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
        if let Ok(_) = check_if_missing_title(sheet.clone()) {
            for row in sheet.rows() {
                for find_pair in find_rows.iter() {}
            }
        }
    }
}

pub fn check_if_missing_title(sheet: Range<DataType>) -> Result<(), ExcelScraperError> {
    let top_left = sheet.start().unwrap();
    let bottom_right = sheet.end().unwrap();
    let top_right = (bottom_right.0, top_left.1);

    if Range::<String>::new(top_left, top_right).is_empty() {
        return Ok(());
    };
    return Err(ExcelScraperError::MissingTitle);
}
