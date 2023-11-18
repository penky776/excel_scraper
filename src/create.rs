use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::SystemTime,
};

use calamine::{DataType, Range};
use rust_xlsxwriter::Workbook;

pub fn construct_row_data(
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    // find_data: Vec<Vec<Option<String>>>, // example: [[TITLE, title1], [DATA, data1]]
    cells_data_was_found_in: Vec<(u32, u32)>,
    output_titles: Arc<Mutex<Vec<String>>>,
    all_titles_range: Arc<Range<usize>>, // of current sheet
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
    path: Arc<PathBuf>,
) {
    // collect all titles of the current sheet, in the order of the current sheet
    let mut all_titles = Vec::new();
    for i in all_titles_range.cells() {
        let title_cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
        let title = sheet.get_value(title_cell).unwrap().as_string();

        // title will never be None value so unwrap() can be used safely here
        all_titles.push(title.unwrap());
    }

    // add any additional titles to the output_titles vec
    let mut output_titles = output_titles.lock().unwrap();

    for title in &all_titles {
        if !output_titles.contains(&title) {
            output_titles.push(title.to_string());
        }
    }

    // get row of the current table using the max width of the table
    // (row, column) is the format calamine uses
    let row_number = cells_data_was_found_in[0].0;
    let bottom_right = sheet.end().unwrap();
    let last_column_number = bottom_right.1;

    // so range should be (row_number, 0) to (row_number, last_column_number)
    eprintln!(
        "range of row is ({:?}, 0) to ({:?}, {:?})",
        row_number, row_number, last_column_number
    );

    let mut row_data: Vec<String> = Vec::new();

    let mut i = 0;
    while i <= last_column_number {
        let data = sheet.get_value((row_number, i));
        eprintln!("data {:?}", data);
        match data {
            Some(val) => row_data.push(val.as_string().unwrap()),
            None => {
                row_data.push("".to_string());
            }
        }
        i += 1;
    }

    eprintln!("row_data {:?}", row_data);

    // construct row in pre-defined format
    let mut output_row: Vec<String> = Vec::new();
    // Convert Arc<SystemTime> to a string
    let last_modified = match Arc::try_unwrap(last_modified) {
        Ok(sys_time) => match sys_time.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(duration) => duration.as_secs().to_string(),
            Err(_) => "ERROR".to_string(),
        },
        Err(_) => "ERROR".to_string(),
    };

    output_row.push(last_modified);
    output_row.push(file_number.to_string());

    // TODO: serial number and file number - serial number

    output_row.push(path.file_name().unwrap().to_str().unwrap().to_string());

    let mut output_titles_to_indices = HashMap::new();

    for (index, output_title) in output_titles.iter().enumerate() {
        output_titles_to_indices.insert(output_title.to_string(), index);
    }

    let mut output_row_data = reorder_data(row_data.clone(), all_titles, output_titles_to_indices);
    output_row.append(&mut output_row_data);

    eprintln!("row data: {:?}", row_data);
    eprintln!("output row data: {:?}", output_row_data);
    eprintln!("output row: {:?}", output_row);

    // add to found_rows
    let mut found_rows = found_rows.lock().unwrap();

    found_rows.append(&mut vec![output_row]);
}

fn reorder_data(
    data: Vec<String>,
    current_titles_order: Vec<String>,
    output_titles_to_indices: HashMap<String, usize>,
) -> Vec<String> {
    let mut reordered_data = vec!["".to_string(); current_titles_order.len()]; // Create a new empty vector with the same length as the titles_order

    for (index, title) in current_titles_order.iter().enumerate() {
        if let Some(&data_index) = output_titles_to_indices.get(title) {
            reordered_data[index] = data[data_index].clone(); // Copy the corresponding data to the reordered vector
        }
    }

    reordered_data
}

pub fn create_excel_file(rows: Vec<Vec<String>>) {
    let mut workbook = Workbook::new();

    // Add a worksheet to the workbook.
    let worksheet = workbook.add_worksheet();

    let mut n = 0;
    let mut row = 0;

    for data in rows.iter() {
        while n < data.len() {
            worksheet
                .write(row, n.try_into().unwrap(), data[n].clone())
                .unwrap();
            n += 1;
        }
        n = 0;
        row += 1;
    }

    workbook.save("output.xlsx").unwrap();
}
