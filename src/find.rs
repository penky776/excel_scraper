use calamine::{open_workbook, DataType, Range, Reader, Xlsx};
use futures::future::try_join_all;
use log::info;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::SystemTime,
};
use tokio::sync::mpsc::{channel, Sender};

use crate::{create::construct_row_data, error::ExcelScraperError};

#[derive(Deserialize, Clone, Serialize)]
pub struct ExcelData {
    #[serde(rename = "data")]
    pub data: Vec<String>,
    pub title: Vec<String>,
}

pub async fn search_excel_file(
    find_rows: Vec<String>,
    path: PathBuf,
    file_number: u32,
    output_titles: Vec<String>,
) -> Result<(Vec<Vec<String>>, Vec<String>), ExcelScraperError> {
    let mut output_titles = output_titles;

    // Changes
    // output_titles.insert(0, "LAST MODIFIED".to_string());
    // output_titles.insert(1, "FILE NUMBER".to_string());
    // output_titles.insert(2, "SERIAL NUMBER".to_string());
    // output_titles.insert(3, "FILE NUMBER - SERIAL NUMBER".to_string());
    // output_titles.insert(4, "FILE NAME".to_string());

    output_titles.insert(0, "LAST MODIFIED".to_string());

    output_titles.insert(1, "FILE NUMBER".to_string());
    // output_titles.insert(2, "File Number".to_string()); // red

    output_titles.insert(2, "SERIAL NUMBER".to_string());
    output_titles.insert(3, "Serial Number".to_string()); // red

    output_titles.insert(4, "FILE NUMBER - SERIAL NUMBER".to_string());
    output_titles.insert(5, "FILE NAME".to_string());

    info!("output titles = {:?}", output_titles);

    let metadata = fs::metadata(path.clone()).unwrap();

    let last_modified = if let Ok(time) = metadata.created() {
        time
    } else {
        SystemTime::now() // this is an error
    };

    info!("opening {:?}", &path);
    let mut excel: Xlsx<_> = open_workbook(path.clone()).unwrap();

    // configure rows
    let modified_rows: Vec<Option<String>> = find_rows
        .into_iter()
        .map(|cell| if cell.is_empty() { None } else { Some(cell) })
        .collect();

    // Example
    // [[[TITLE, title1], [DATA, data1]], [[TITLE2, title2]]]
    // Find rows with both TITLE is title1 AND DATA is data1, and find rows with TITLE is title2
    let find_rows: Vec<Vec<Vec<Option<String>>>> =
        configure_find_rows_data_into_format(modified_rows);

    info!("find rows with: {:?}", find_rows);

    if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
        if let Ok(titles_range) = check_if_missing_title(sheet.clone()) {
            let found_rows: Arc<Mutex<Vec<Vec<String>>>> = Arc::new(Mutex::new(Vec::new()));
            let mut process_futures = Vec::new();
            let path = Arc::new(path);
            let file_number = Arc::new(file_number);
            let last_modified = Arc::new(last_modified);
            let output_titles = Arc::new(Mutex::new(output_titles));

            for find_data in find_rows.iter() {
                let all_titles = Arc::new(Range::<usize>::new(titles_range.0, titles_range.1));
                let sheet = Arc::new(sheet.clone());

                let found_rows = Arc::clone(&found_rows);

                process_futures.push(tokio::spawn(process(
                    find_data.clone(),
                    sheet,
                    found_rows,
                    all_titles,
                    path.clone(),
                    file_number.clone(),
                    last_modified.clone(),
                    output_titles.clone(),
                )));
            }

            match try_join_all(process_futures).await {
                Ok(_) => {
                    info!("rows found: {:?}", found_rows.lock().unwrap());
                    return Ok((
                        found_rows.lock().unwrap().to_vec(),
                        output_titles.lock().unwrap().to_vec(),
                    ));
                }
                Err(_) => return Err(ExcelScraperError::UnableToSearchExcelFile),
            }
        }
    }
    Err(ExcelScraperError::UnableToSearchExcelFile)
}

async fn process(
    find_data: Vec<Vec<Option<String>>>,
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    all_titles: Arc<Range<usize>>,
    path: Arc<PathBuf>,
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
    output_titles: Arc<Mutex<Vec<String>>>,
) {
    let (tx, mut rx) = channel::<()>(100);

    thread::spawn(move || {
        scheduler(
            find_data,
            sheet,
            found_rows,
            all_titles,
            path,
            file_number,
            last_modified,
            output_titles,
            tx,
        )
    });

    rx.recv().await;
}

fn scheduler(
    find_data: Vec<Vec<Option<String>>>, // example: [[TITLE, title1], [DATA, data1]]
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    all_titles: Arc<Range<usize>>,
    path: Arc<PathBuf>,
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
    output_titles: Arc<Mutex<Vec<String>>>,
    tx: Sender<()>,
) {
    let last_row_number = sheet.end().unwrap().0;

    let mut cells_data_was_found_in = Vec::new();

    // for each data in find_data, check with all the possible titles
    'find_data: for data in find_data.iter() {
        'title: for i in all_titles.cells() {
            let title_cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
            let title = sheet.get_value(title_cell).unwrap().as_string().unwrap();
            let title = Some(title.replace("\r", "").replace("\n", ""));

            info!("{:?} = {:?}?", title, data[0]);

            if data[0] != Some("UNKNOWN".to_string()) {
                if title == data[0] {
                    let mut find_data_in_column = find_data_in_column(
                        title_cell,
                        last_row_number,
                        sheet.clone(),
                        data[1].clone(),
                    );
                    match find_data_in_column.0 {
                        true => {
                            cells_data_was_found_in.append(&mut find_data_in_column.1);

                            continue 'find_data;
                        }
                        false => {
                            return;
                        }
                    }
                }
            }
            // if we don't know the title
            else {
                let mut find_data_in_column = find_data_in_column(
                    title_cell,
                    last_row_number,
                    sheet.clone(),
                    data[1].clone(),
                );
                match find_data_in_column.0 {
                    true => {
                        cells_data_was_found_in.append(&mut find_data_in_column.1);

                        continue 'title;
                    }
                    false => {
                        continue 'title;
                    }
                }
            }
        }
    }

    info!("cells data was found in: {:?}", cells_data_was_found_in);

    let row_numbers = get_row_numbers_with_count(&cells_data_was_found_in, find_data.len());
    info!("row numbers that are valid: {:?}", row_numbers);

    // if return is not called here that means the row analysed with the conditions set is present in the current sheet
    // hence, construct row data and assign to the mutex here

    construct_row_data(
        sheet,
        found_rows,
        row_numbers,
        output_titles,
        all_titles,
        file_number,
        last_modified,
        path,
    );

    tx.blocking_send(()).unwrap();
}

fn get_row_numbers_with_count(coordinates: &[(u32, u32)], count: usize) -> Vec<u32> {
    let mut x_counts = std::collections::HashMap::new();

    for &(x, _) in coordinates {
        *x_counts.entry(x).or_insert(0) += 1;
    }

    let mut result = Vec::new();
    for (&x, &occurrences) in &x_counts {
        if occurrences == count {
            result.push(x);
        }
    }

    result
}

fn find_data_in_column(
    title_cell: (u32, u32),
    last_row_number: u32,
    sheet: Arc<Range<DataType>>,
    val_to_find: Option<String>,
) -> (bool, Vec<(u32, u32)>) {
    // increment row position to go down the column
    let mut title_cell = title_cell;
    let mut cells_in_column = Vec::new();
    let mut found = Vec::new();

    while title_cell.0 < last_row_number {
        title_cell.0 += 1; // Increment the row number
        cells_in_column.push((title_cell.0, title_cell.1));
    }

    // info!("cells in column = {:?}", cells_in_column);
    for cell in cells_in_column.iter() {
        match sheet.get_value(*cell) {
            Some(val) => {
                // info!("is {:?} = {:?}", val.as_string(), val_to_find);

                if let Some(val) = val.as_string() {
                    if Some(val) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_date() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_datetime() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_duration() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_f64() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_i64() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                } else if let Some(val) = val.as_time() {
                    if Some(val.to_string()) == val_to_find {
                        found.push(*cell);
                    }
                }
            }
            None => {
                if val_to_find == None {
                    found.push(*cell);
                }
            }
        }
    }

    if found.len() != 0 {
        return (true, found);
    } else {
        return (false, found);
    }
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

    info!("top_right: {:?}", top_right);
    info!("top_left: {:?}", top_left);
    info!("bottom_right: {:?}", bottom_right);
    info!("Range for title cells: [{:?}, {:?}]", top_left, top_right);

    for i in Range::<usize>::new(top_left, top_right).cells() {
        let cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
        info!("{:?}", cell);

        //  check if title field cell is empty
        if sheet.get_value(cell) == Some(&DataType::Empty) {
            return Err(ExcelScraperError::MissingTitle);
        }
    }
    return Ok((top_left, top_right));
}
