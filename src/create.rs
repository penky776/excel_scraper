use std::{
    sync::{Arc, Mutex},
    time::SystemTime,
};

use calamine::{DataType, Range};
use rust_xlsxwriter::Workbook;

pub fn construct_row_data(
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    find_data: Vec<Vec<Option<String>>>, // example: [[TITLE, title1], [DATA, data1]]
    cells_data_was_found_in: Vec<(u32, u32)>,
    output_titles: Arc<Mutex<Vec<String>>>,
    all_titles_range: Arc<Range<usize>>, // of current sheet
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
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

    for title in all_titles {
        if !output_titles.contains(&title) {
            output_titles.push(title);
        }
    }

    // get row of the current table using the max width of the table
    // TODO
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
