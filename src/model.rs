use axum::response::IntoResponse;
use calamine::{open_workbook, DataType, Range, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::ExcelScraperError;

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

    // configure rows
    let modified_rows: Vec<Option<String>> = find_rows
        .into_iter()
        .map(|cell| if cell.is_empty() { None } else { Some(cell) })
        .collect();
    let find_rows = configure_find_rows_data_into_format(&modified_rows, no_of_columns);

    eprintln!("rows to find: {:?}", find_rows);

    if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
        if let Ok(_) = check_if_missing_title(sheet.clone()) {
            'row: for row in sheet.rows() {
                eprintln!("moving on to next row in sheet...");
                'find_row: for find_row in find_rows.iter() {
                    eprintln!("finding row {:?}...", find_row);
                    let mut find_cell = find_row.into_iter();

                    'cell: for cell in row.iter() {
                        let find_cell_1 = find_cell.next();

                        let cell = cell.as_string();
                        eprintln!("is {:?} = {:?}?", find_cell_1, cell);

                        match cell {
                            Some(cell) => {
                                if let Some(find_cell) = find_cell_1 {
                                    if find_cell.clone().unwrap() == cell {
                                        eprintln!("cell match!");
                                        // check for the next cell in find_row with next cell in row.
                                        continue 'cell;
                                    }
                                }
                            }
                            None => {
                                if find_cell_1 == None {
                                    eprintln!("cell match!");
                                    // check for the next cell in find_row with next cell in row.
                                    continue 'cell;
                                }
                            }
                        }

                        eprintln!("row didnt match");
                        // move on to the next find_row
                        continue 'find_row;
                    }
                }
            }
        }
    }
}

pub fn configure_find_rows_data_into_format(
    find_rows: &Vec<Option<String>>,
    no_of_columns: u32,
) -> Vec<&[Option<String>]> {
    let row_slices: Vec<&[Option<String>]> = find_rows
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
        eprintln!("{:?}", cell);

        //  check if title field cell is empty
        if sheet.get_value(cell) == Some(&DataType::Empty) {
            return Err(ExcelScraperError::MissingTitle);
        }
    }
    return Ok(());
}
