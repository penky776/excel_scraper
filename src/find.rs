use axum::response::IntoResponse;
use calamine::{open_workbook, DataType, Range, Reader, Xlsx};
use futures::future::try_join_all;
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    thread,
};
use tokio::sync::mpsc::{channel, Sender};

use crate::error::ExcelScraperError;

#[derive(Deserialize, Clone, Serialize)]
pub struct ExcelData {
    #[serde(rename = "data")]
    pub data: Vec<String>,
    pub dir_path: String,
    pub no_of_columns: u32,
}

pub async fn search_excel_file<P: AsRef<Path> + std::fmt::Debug>(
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

    // Example
    // [[[TITLE, title1], [DATA, data1]], [[TITLE, title2]]]
    // Find rows with both TITLE is title1 AND DATA is data1, and find rows with TITLE is title2
    let find_rows: Vec<Vec<Vec<Option<String>>>> =
        configure_find_rows_data_into_format(modified_rows);

    eprintln!("find rows with: {:?}", find_rows);

    if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
        if let Ok(titles_range) = check_if_missing_title(sheet.clone()) {
            let found_rows: Arc<Mutex<Vec<Vec<String>>>> = Arc::new(Mutex::new(Vec::new()));
            let mut process_futures = Vec::new();

            for find_data in find_rows.iter() {
                let all_titles = Arc::new(Range::<usize>::new(titles_range.0, titles_range.1));
                let sheet = Arc::new(sheet.clone());

                let found_rows = Arc::clone(&found_rows);

                process_futures.push(tokio::spawn(process(
                    find_data.clone(),
                    sheet,
                    found_rows,
                    all_titles,
                )));
            }

            match try_join_all(process_futures).await {
                Ok(_) => {
                    eprintln!("rows found: {:?}", found_rows.lock().unwrap());
                }
                Err(_) => eprintln!("Something went wrong..."),
            }
        }
    }
}

async fn process(
    find_data: Vec<Vec<Option<String>>>,
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    all_titles: Arc<Range<usize>>,
) {
    let (tx, mut rx) = channel::<()>(100);

    thread::spawn(move || scheduler(find_data, sheet, found_rows, all_titles, tx));

    rx.recv().await;
}

fn scheduler(
    find_data: Vec<Vec<Option<String>>>,
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    all_titles: Arc<Range<usize>>,
    tx: Sender<()>,
) {
    // TODO
    let last_row_number = sheet.end().unwrap().0;

    tx.blocking_send(()).unwrap();
}

pub fn configure_find_rows_data_into_format(
    find_rows: Vec<Option<String>>,
) -> Vec<Vec<Vec<Option<String>>>> {
    let new_vec: Vec<Vec<Option<String>>> = find_rows.into_iter().fold(Vec::new(), |mut acc, x| {
        if x == Some("[NEW_CONDITION]".to_string()) {
            acc.push(Vec::new());
            return acc;
        } else if acc.is_empty() {
            acc.push(Vec::new());
        }

        acc.last_mut().unwrap().push(x.clone());

        acc
    });

    let mut new_vec_with_data_pairs: Vec<Vec<Vec<Option<String>>>> = Vec::new();

    for i in new_vec.iter() {
        let data_pairs: Vec<Vec<Option<String>>> =
            i.chunks(2).map(|chunk| chunk.to_vec()).collect();

        new_vec_with_data_pairs.push(data_pairs)
    }

    return new_vec_with_data_pairs;
}

pub fn check_if_missing_title(
    sheet: Range<DataType>,
) -> Result<((u32, u32), (u32, u32)), ExcelScraperError> {
    let top_left = sheet.start().unwrap();
    let bottom_right = sheet.end().unwrap();
    // (row, column)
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
    return Ok((top_left, top_right));
}
