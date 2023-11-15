use axum::response::IntoResponse;
use calamine::{open_workbook, Cell, DataType, Range, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

use crate::error::ExcelScraperError;

// #[derive(Deserialize, Serialize, Clone)]
// pub struct ExcelData<T> {
//     pub dir_path: String,
//     pub data: Vec<T>,
// }

#[derive(Deserialize, Clone, Serialize)]
pub struct ExcelData {
    #[serde(rename = "data")]
    pub data: Vec<String>,
    pub dir_path: String,
    pub no_of_columns: u32,
}

pub fn search_excel_file<P: AsRef<Path> + std::fmt::Debug>(
    find_rows: Vec<String>,
    path: P,
    no_of_columns: u32,
) -> impl IntoResponse {
    eprintln!("opening {:?}", &path);
    let mut excel: Xlsx<_> = open_workbook(path).unwrap();

    let find_rows = configure_find_rows_data_into_format(&find_rows, no_of_columns);

    eprintln!("rows to find: {:?}", find_rows);

    if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
        eprintln!("1");
        if let Ok(_) = check_if_missing_title(sheet.clone()) {
            eprintln!("2");
            for row in sheet.rows() {
                eprintln!("3");
                for (i, &item) in find_rows.iter().enumerate() {
                    println!("item: {:?}", item);
                }
            }
        }
    }
}

pub fn configure_find_rows_data_into_format(
    find_rows: &Vec<String>,
    no_of_columns: u32,
) -> Vec<&[String]> {
    let row_slices = find_rows
        .chunks(no_of_columns.try_into().unwrap())
        .collect();

    return row_slices;
}

pub fn check_if_missing_title(sheet: Range<DataType>) -> Result<(), ExcelScraperError> {
    let top_left = sheet.start().unwrap();
    let bottom_right = sheet.end().unwrap();
    let top_right = (top_left.0, bottom_right.1);

    eprintln!("top_right: {:?}", top_right);
    eprintln!("top_left: {:?}", top_left);
    eprintln!("bottom_right: {:?}", bottom_right);
    eprintln!("Range for title cells: [{:?}, {:?}]", top_left, top_right);

    for i in Range::<usize>::new(top_left, top_right).cells() {
        let cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
        println!("{:?}", cell);

        //  check if cell is empty
        if sheet.get_value(cell) == Some(&DataType::Empty) {
            return Err(ExcelScraperError::MissingTitle);
        }
    }
    return Ok(());
}
