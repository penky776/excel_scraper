use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::SystemTime,
};

use calamine::{DataType, Range};
use chrono::{DateTime, Datelike, Local, Timelike};
use log::info;
use rust_xlsxwriter::{Color, Format, Workbook};

use crate::find::configure_find_rows_data_into_format;

pub fn construct_row_data(
    sheet: Arc<Range<DataType>>,
    found_rows: Arc<Mutex<Vec<Vec<String>>>>,
    row_numbers: Vec<u32>,
    output_titles: Arc<Mutex<Vec<String>>>,
    all_titles_range: Arc<Range<usize>>, // of current sheet
    file_number: Arc<u32>,
    last_modified: Arc<SystemTime>,
    path: Arc<PathBuf>,
) {
    for row_number in row_numbers.iter() {
        // collect all titles of the current sheet, in the order of the current sheet
        let mut all_titles = Vec::new();
        all_titles.push("LAST MODIFIED".to_string());
        all_titles.push("FILE NUMBER".to_string());

        all_titles.push("File Number".to_string()); // red

        all_titles.push("SERIAL NUMBER".to_string());

        all_titles.push("Serial Number".to_string()); // red

        all_titles.push("FILE NUMBER - SERIAL NUMBER".to_string());
        all_titles.push("FILE NAME".to_string());
        for i in all_titles_range.cells() {
            let title_cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
            let title = sheet.get_value(title_cell).unwrap().as_string();

            // title will never be None value so unwrap() can be used safely here
            all_titles.push(title.unwrap());
        }
        all_titles.iter_mut().for_each(|s| {
            *s = s.replace("\r", "").replace("\n", "");
        });
        info!("all titles in current sheet: {:?}", all_titles);

        let mut output_titles = output_titles.lock().unwrap();
        output_titles.iter_mut().for_each(|s| {
            *s = s.replace("\r", "").replace("\n", "");
        });

        info!("output titles: {:?}", output_titles);

        // add output tiles that arent in current sheet to all_titles
        for i in output_titles.iter() {
            if !all_titles.contains(i) {
                all_titles.push(i.to_string());
            }
        }

        info!("updated titles in wrong order: {:?}", all_titles);

        // get row of the current table using the max width of the table
        // (row, column) is the format calamine uses

        let bottom_right = sheet.end().unwrap();
        let last_column_number = bottom_right.1;

        // so range should be (row_number, 0) to (row_number, last_column_number)
        info!(
            "range of row is ({:?}, 0) to ({:?}, {:?})",
            row_number, row_number, last_column_number
        );

        // assign data to the first six columns
        let mut row_data: Vec<String> = Vec::new();

        // Convert Arc<SystemTime> to relevant format
        let datetime: DateTime<Local> = (*last_modified).into();
        let formatted_time = datetime.format("%Y-%m-%d %H:%M:%S").to_string();

        row_data.push(formatted_time);

        // serial number and file number - serial number

        row_data.push(file_number.to_string());
        row_data.push(file_number.to_string()); // this is a temporary value to be replaced in create_excel_file()

        let serial_number = row_number.to_string();
        let file_number_to_serial_number = file_number.to_string() + "-" + &serial_number;

        row_data.push(serial_number.clone());
        row_data.push(serial_number); // this is a temporary value to be replaced in create_excel_file()
        row_data.push(file_number_to_serial_number);

        row_data.push(path.file_name().unwrap().to_str().unwrap().to_string());

        let mut i = 0;
        while i <= (output_titles.len() - 1) {
            let data = sheet.get_value((*row_number, i.try_into().unwrap()));
            info!("data {:?}", data);
            match data {
                Some(val) => {
                    if val == &DataType::Empty {
                        row_data.push("".to_string())
                    } else {
                        if let Some(convert_me) = val.as_string() {
                            row_data.push(convert_me.replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_date() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_time() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_datetime() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_duration() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_f64() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        } else if let Some(convert_me) = val.as_i64() {
                            row_data
                                .push(convert_me.to_string().replace("\r", "").replace("\n", ""))
                        }
                    }
                }

                None => {
                    row_data.push("".to_string());
                }
            }
            i += 1;
        }

        // construct row in pre-defined format
        let mut output_row: Vec<String> = Vec::new();

        let mut output_titles_to_indices = HashMap::new();

        for (index, output_title) in output_titles.iter().enumerate() {
            output_titles_to_indices.insert(output_title.to_string(), index);
        }

        let mut output_row_data =
            reorder_data(row_data.clone(), all_titles, output_titles_to_indices);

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
    current_titles_order: Vec<String>,
    output_titles_to_indices: HashMap<String, usize>,
) -> Vec<String> {
    let mut reordered_data = vec!["".to_string(); current_titles_order.len()];
    info!("reordered_data initially is {:?}", reordered_data);

    for (index, title) in current_titles_order.iter().enumerate() {
        if let Some(&data_index) = output_titles_to_indices.get(title) {
            reordered_data[data_index] = row_data[index].clone(); // Copy the corresponding data to the reordered vector

            info!("update reordered_data {:?}", reordered_data);
        }
    }

    reordered_data
}

pub fn create_excel_file(mut rows: Vec<Vec<String>>, find_rows: Vec<String>) -> (Vec<u8>, String) {
    let mut workbook = Workbook::new();
    // Add a worksheet to the workbook.
    let worksheet = workbook.add_worksheet();

    let main_filename = &rows[1][6];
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

    // configure rows
    let modified_rows: Vec<Option<String>> = find_rows
        .into_iter()
        .map(|cell| if cell.is_empty() { None } else { Some(cell) })
        .collect();

    // Example
    // [[[TITLE, title1], [DATA, data1]], [[TITLE2, title2]]]
    // [[[TITLE1, DATA1], [TITLE2, DATA2]], [[TITLE3, DATA3]]]
    // Find rows with both TITLE is title1 AND DATA is data1, and find rows with TITLE is title2
    let find_rows: Vec<Vec<Vec<Option<String>>>> =
        configure_find_rows_data_into_format(modified_rows);

    let mut n = 0;
    let mut row = 0;

    let format_red = Format::new().set_font_color(Color::RGB(0xf51000));
    let format_only_data = Format::new().set_background_color(Color::RGB(0xe9ed07));
    let format_data_and_title = Format::new().set_background_color(Color::RGB(0xcc4e3d));

    let mut written_data = false;

    let mut serial_number_red = 1;
    let mut serial_number_red_title_written = false;
    let mut file_number_red = 1;
    let mut last_filename = rows[1][6].clone();
    let mut file_number_red_title_written = false;

    // data[6] is always a title
    for data in rows.iter_mut() {
        while n < data.len() {
            if n == 5 {
                data[n] = data[1].clone() + "-" + &data[3];
            }

            for condition in find_rows.iter() {
                for find_data in condition.iter() {
                    if find_data[0] == Some("UNKNOWN".to_owned())
                        && data[n] == find_data[1].clone().unwrap()
                    {
                        if n == 2 || n == 4 {
                            if n == 4 && serial_number_red_title_written == true {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        serial_number_red.to_string(),
                                        &format_red,
                                    )
                                    .unwrap();

                                serial_number_red += 1;
                            } else if n == 4 && serial_number_red_title_written == false {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        data[n].clone(),
                                        &format_red,
                                    )
                                    .unwrap();
                                serial_number_red_title_written = true;
                            } else if n == 2 && file_number_red_title_written == false {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        data[n].clone(),
                                        &format_red,
                                    )
                                    .unwrap();
                                file_number_red_title_written = true;
                            } else if n == 2 && file_number_red_title_written == true {
                                let current_filename = data[6].clone();
                                if current_filename == last_filename {
                                    worksheet
                                        .write_string_with_format(
                                            row,
                                            n.try_into().unwrap(),
                                            file_number_red.to_string(),
                                            &format_red,
                                        )
                                        .unwrap();
                                } else {
                                    file_number_red += 1;
                                    worksheet
                                        .write_string_with_format(
                                            row,
                                            n.try_into().unwrap(),
                                            file_number_red.to_string(),
                                            &format_red,
                                        )
                                        .unwrap();
                                    last_filename = current_filename;
                                }
                            }
                        } else if n <= 6 {
                            worksheet
                                .write(row, n.try_into().unwrap(), data[n].clone())
                                .unwrap();
                        } else {
                            worksheet
                                .write_string_with_format(
                                    row,
                                    n.try_into().unwrap(),
                                    data[n].clone(),
                                    &format_only_data,
                                )
                                .unwrap();
                        }

                        written_data = true;
                    } else if find_data[0] != Some("UNKNOWN".to_owned())
                        && data[n] == find_data[1].clone().unwrap()
                    {
                        if n == 2 || n == 4 {
                            if n == 4 && serial_number_red_title_written == true {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        serial_number_red.to_string(),
                                        &format_red,
                                    )
                                    .unwrap();

                                serial_number_red += 1;
                            } else if n == 4 && serial_number_red_title_written == false {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        data[n].clone(),
                                        &format_red,
                                    )
                                    .unwrap();
                                serial_number_red_title_written = true;
                            } else if n == 2 && file_number_red_title_written == false {
                                worksheet
                                    .write_string_with_format(
                                        row,
                                        n.try_into().unwrap(),
                                        data[n].clone(),
                                        &format_red,
                                    )
                                    .unwrap();
                                file_number_red_title_written = true;
                            } else if n == 2 && file_number_red_title_written == true {
                                let current_filename = data[6].clone();
                                if current_filename == last_filename {
                                    worksheet
                                        .write_string_with_format(
                                            row,
                                            n.try_into().unwrap(),
                                            file_number_red.to_string(),
                                            &format_red,
                                        )
                                        .unwrap();
                                } else {
                                    file_number_red += 1;
                                    worksheet
                                        .write_string_with_format(
                                            row,
                                            n.try_into().unwrap(),
                                            file_number_red.to_string(),
                                            &format_red,
                                        )
                                        .unwrap();
                                    last_filename = current_filename;
                                }
                            }
                        } else if n <= 6 {
                            worksheet
                                .write(row, n.try_into().unwrap(), data[n].clone())
                                .unwrap();
                        } else {
                            worksheet
                                .write_string_with_format(
                                    row,
                                    n.try_into().unwrap(),
                                    data[n].clone(),
                                    &format_data_and_title,
                                )
                                .unwrap();
                        }

                        written_data = true;
                    }
                }
            }

            if written_data != true {
                if n == 2 || n == 4 {
                    if n == 4 && serial_number_red_title_written == true {
                        worksheet
                            .write_string_with_format(
                                row,
                                n.try_into().unwrap(),
                                serial_number_red.to_string(),
                                &format_red,
                            )
                            .unwrap();

                        serial_number_red += 1;
                    } else if n == 4 && serial_number_red_title_written == false {
                        worksheet
                            .write_string_with_format(
                                row,
                                n.try_into().unwrap(),
                                data[n].clone(),
                                &format_red,
                            )
                            .unwrap();
                        serial_number_red_title_written = true;
                    } else if n == 2 && file_number_red_title_written == false {
                        worksheet
                            .write_string_with_format(
                                row,
                                n.try_into().unwrap(),
                                data[n].clone(),
                                &format_red,
                            )
                            .unwrap();
                        file_number_red_title_written = true;
                    } else if n == 2 && file_number_red_title_written == true {
                        let current_filename = data[6].clone();
                        if current_filename == last_filename {
                            worksheet
                                .write_string_with_format(
                                    row,
                                    n.try_into().unwrap(),
                                    file_number_red.to_string(),
                                    &format_red,
                                )
                                .unwrap();
                        } else {
                            file_number_red += 1;
                            worksheet
                                .write_string_with_format(
                                    row,
                                    n.try_into().unwrap(),
                                    file_number_red.to_string(),
                                    &format_red,
                                )
                                .unwrap();
                            last_filename = current_filename;
                        }
                    }
                } else {
                    worksheet
                        .write(row, n.try_into().unwrap(), data[n].clone())
                        .unwrap();
                }
            }
            n += 1;
            written_data = false;
        }
        n = 0;
        row += 1;
    }

    let output_file = (workbook.save_to_buffer().unwrap(), output_filename);

    return output_file;
}
