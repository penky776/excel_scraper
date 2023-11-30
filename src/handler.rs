use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use askama::Template;
use axum::{
    extract::{Multipart, State},
    response::{Html, IntoResponse},
};
use axum_extra::extract::Query;
use calamine::{open_workbook, Range, Reader, Xlsx};
use log::{error, info};
use walkdir::WalkDir;

use crate::{
    create::create_excel_file,
    find::{check_if_missing_title, search_excel_file, ExcelData},
};

pub async fn index() -> Html<&'static str> {
    return Html(std::include_str!("../assets/index.html"));
}

#[derive(Template)]
#[template(path = "template.html")]
struct MyTemplate<'a> {
    titles: Vec<&'a str>,
}

pub async fn upload(
    State(state_original): State<PathBuf>,
    mut payload: Multipart,
) -> impl IntoResponse {
    info!("{:?}", state_original.clone());

    while let Some(field) = payload.next_field().await.unwrap() {
        let mut field = field;

        let file_name = field.file_name().unwrap_or("file.xlsx");
        let file_path = state_original.clone().join(file_name);

        info!("{:?}", file_path);

        // Write the file to the temporary directory
        let mut file = fs::File::create(&file_path).unwrap();

        while let Some(chunk) = field.chunk().await.unwrap() {
            let data = chunk;
            file.write_all(&data).unwrap();
        }
    }
    return generate_index_temp(&state_original.clone());
}

pub fn generate_index_temp(path: &Path) -> impl IntoResponse {
    let mut highest_row_number = 0;
    let mut sheet_with_the_highest_row_number = Vec::new();
    let mut title_range_of_path_with_highest_row_number: ((u32, u32), (u32, u32)) =
        ((0, 0), (0, 0));

    for entry in WalkDir::new(path) {
        if let Ok(entry) = entry {
            if entry.path().is_file() {
                if let Some(extension) = entry.path().extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if extension_str == "xls" || extension_str == "xlsx" {
                        let path = entry.path().to_path_buf();

                        let mut excel: Xlsx<_> = open_workbook(path.clone()).unwrap();

                        if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
                            if let Ok(title_range) = check_if_missing_title(sheet.clone()) {
                                // (row, column)
                                let bottom_right = sheet.end().unwrap();
                                if bottom_right.0 > highest_row_number {
                                    highest_row_number = bottom_right.0;
                                    sheet_with_the_highest_row_number.push(sheet);
                                    title_range_of_path_with_highest_row_number = title_range;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let all_titles_range = Range::<usize>::new(
        title_range_of_path_with_highest_row_number.0,
        title_range_of_path_with_highest_row_number.1,
    );

    let mut all_titles = Vec::new();

    for i in all_titles_range.cells() {
        let title_cell = (u32::try_from(i.0).unwrap(), u32::try_from(i.1).unwrap());
        let title = sheet_with_the_highest_row_number
            .last()
            .unwrap()
            .get_value(title_cell)
            .unwrap()
            .as_string();

        all_titles.push(title.unwrap().replace("\r", "").replace("\n", ""));
    }

    // get additional titles

    for entry in WalkDir::new(path) {
        if let Ok(entry) = entry {
            if entry.path().is_file() {
                if let Some(extension) = entry.path().extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if extension_str == "xls" || extension_str == "xlsx" {
                        let path = entry.path().to_path_buf();

                        let mut excel: Xlsx<_> = open_workbook(path.clone()).unwrap();

                        if let Some(Ok(sheet)) = excel.worksheet_range_at(0) {
                            if let Ok(title_range) = check_if_missing_title(sheet.clone()) {
                                let all_titles_additional =
                                    Range::<usize>::new(title_range.0, title_range.1);
                                for title in all_titles_additional.cells() {
                                    let title_cell = (
                                        u32::try_from(title.0).unwrap(),
                                        u32::try_from(title.1).unwrap(),
                                    );
                                    let title_new =
                                        sheet.get_value(title_cell).unwrap().as_string().unwrap();
                                    if !all_titles
                                        .contains(&title_new.replace("\r", "").replace("\n", ""))
                                    {
                                        all_titles
                                            .push(title_new.replace("\r", "").replace("\n", ""));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let borrowed_titles = all_titles.iter().map(|s| s.as_str()).collect();

    let template = MyTemplate {
        titles: borrowed_titles,
    };

    return Html(template.render().unwrap());
}

pub async fn scrape_excel(
    State(state_original): State<PathBuf>,
    Query(excel_data): Query<ExcelData>,
) -> impl IntoResponse {
    let temp_path = state_original;

    info!("{:?}", excel_data.data);

    let mut file_number = 0;

    let mut output_rows: Vec<Vec<String>> = Vec::new();

    let mut output_titles: Vec<String> = Vec::new();

    for entry in WalkDir::new(temp_path) {
        if let Ok(entry) = entry {
            // Check if the file has a valid extension
            if entry.path().is_file() {
                if let Some(extension) = entry.path().extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if extension_str == "xls" || extension_str == "xlsx" {
                        info!("Searching excel file: {:?}", entry.path());
                        let path = entry.path().to_path_buf();
                        file_number += 1;
                        let rows_found = search_excel_file(
                            excel_data.data.clone(),
                            path,
                            file_number,
                            excel_data.title.clone(),
                        )
                        .await;

                        match rows_found {
                            Ok(mut val) => {
                                output_rows.append(&mut val.0);
                                output_titles = val.1;
                            }
                            Err(_) => {
                                error!("Something went wrong...")
                            }
                        }
                    } else {
                        info!("Ignoring non-Excel file: {:?}", entry.path());
                    }
                }
            }
        }
    }

    output_rows.insert(0, output_titles);
    info!("{:?}", output_rows);
    info!("Generating output file...");
    create_excel_file(output_rows);
}
