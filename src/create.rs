use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::SystemTime,
};

use calamine::{DataType, Range};
use chrono::{DateTime, Datelike, Local, Timelike};
use log::info;
use rust_xlsxwriter::Workbook;

use crate::main;

pub fn construct_row_data(
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    cells_data_was_found_in: Vec<(u32, u32)>,
    output_titles: Arc<Mutex<Vec<String>>>,
    all_titles_range: Arc<Range<usize>>, // of current sheet
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
    path: Arc<PathBuf>,
) {
    for cell_data_found_in in cells_data_was_found_in.iter() {
        // collect all titles of the current sheet, in the order of the current sheet
        let mut all_titles = Vec::new();
        all_titles.push("LAST MODIFIED".to_string());
        all_titles.push("FILE NUMBER".to_string());
        all_titles.push("SERIAL NUMBER".to_string());
        all_titles.push("FILE NUMBER - SERIAL NUMBER".to_string());
        all_titles.push("FILE NAME".to_string());
        for i in all_titles_range.cells() {
            let title_cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
            let title = sheet.get_value(title_cell).unwrap().as_string();

            // title will never be None value so unwrap() can be used safely here
            all_titles.push(title.unwrap());
        }
        info!("all titles in current sheet: {:?}", all_titles);

        let output_titles = output_titles.lock().unwrap();
        info!("output titles: {:?}", output_titles);

        // get row of the current table using the max width of the table
        // (row, column) is the format calamine uses
        let row_number = cell_data_found_in.0;
        let bottom_right = sheet.end().unwrap();
        let last_column_number = bottom_right.1;

        // so range should be (row_number, 0) to (row_number, last_column_number)
        info!(
            "range of row is ({:?}, 0) to ({:?}, {:?})",
            row_number, row_number, last_column_number
        );

        let mut row_data: Vec<String> = Vec::new();

        // Convert Arc<SystemTime> to relevant format
        let datetime: DateTime<Local> = (*last_modified).into();
        let formatted_time = datetime.format("%Y-%m-%d %H:%M:%S").to_string();

        row_data.push(formatted_time);

        // serial number and file number - serial number

        row_data.push(file_number.to_string());

        // assign temporary values to fix later
        let serial_number = row_number.to_string();
        let file_number_to_serial_number = file_number.to_string() + "-" + &serial_number;

        row_data.push(serial_number);
        row_data.push(file_number_to_serial_number);

        row_data.push(path.file_name().unwrap().to_str().unwrap().to_string());

        let mut i = 0;
        while i <= (output_titles.len() - 1) {
            let data = sheet.get_value((row_number, i.try_into().unwrap()));
            info!("data {:?}", data);
            match data {
                Some(val) => {
                    if val == &DataType::Empty {
                        row_data.push("".to_string())
                    } else {
                        row_data.push(val.as_string().unwrap())
                    }
                }

                None => {
                    row_data.push("".to_string());
                }
            }
            i += 1;
        }

        info!("row_data {:?}", row_data);

        // construct row in pre-defined format
        let mut output_row: Vec<String> = Vec::new();

        let mut output_titles_to_indices = HashMap::new();

        for (index, output_title) in output_titles.iter().enumerate() {
            output_titles_to_indices.insert(output_title.to_string(), index);
        }

        let mut output_row_data = reorder_data(
            row_data.clone(),
            output_titles.len(),
            all_titles,
            output_titles_to_indices,
        );

        info!("output row data: {:?}", output_row_data);
        output_row.append(&mut output_row_data);

        info!("row data: {:?}", row_data);
        info!("output row: {:?}", output_row);

        // add to found_rows
        let mut found_rows = found_rows.lock().unwrap();

        found_rows.append(&mut vec![output_row]);
    }
}

fn reorder_data(
    row_data: Vec<String>,
    output_titles_len: usize,
    current_titles_order: Vec<String>,
    output_titles_to_indices: HashMap<String, usize>,
) -> Vec<String> {
    let mut reordered_data = vec!["".to_string(); output_titles_len];

    for (index, title) in current_titles_order.iter().enumerate() {
        if let Some(&data_index) = output_titles_to_indices.get(title) {
            reordered_data[index] = row_data[data_index].clone(); // Copy the corresponding data to the reordered vector
        }
    }

    reordered_data
}

pub fn create_excel_file(mut rows: Vec<Vec<String>>) {
    let mut workbook = Workbook::new();

    // Add a worksheet to the workbook.
    let worksheet = workbook.add_worksheet();

    let main_filename = &rows[1][4];
    info!("main filename is {:?}", main_filename);

    let local_time = Local::now();
    let formatted_time = format!(
        "{:02}{:02}{:02}{:02}",
        local_time.month(),
        local_time.day(),
        local_time.hour(),
        local_time.minute()
    );

    let output_filename = main_filename
        .split('.')
        .next()
        .unwrap_or_default()
        .to_owned()
        + " INDEX - "
        + &formatted_time
        + ".xlsx";

    let mut n = 0;
    let mut row = 0;

    let mut serial_number = 1;
    let mut iteration = 0;

    for data in rows.iter_mut() {
        while n < data.len() {
            if n == 2 {
                if iteration == 0 {
                    data[n] = "SERIAL NUMBER".to_string();
                    iteration += 1;
                } else {
                    data[n] = serial_number.to_string();
                    serial_number += 1;
                }
            }

            if n == 3 {
                data[n] = data[1].clone() + "-" + &data[2];
            }

            worksheet
                .write(row, n.try_into().unwrap(), data[n].clone())
                .unwrap();
            n += 1;
        }
        n = 0;
        row += 1;
    }

    workbook.save(output_filename).unwrap();
}
