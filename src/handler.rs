use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
};

use askama::Template;
use axum::{
    debug_handler,
    extract::{Multipart, State},
    headers::Cookie,
    http::{header, Response, StatusCode},
    response::{Html, IntoResponse},
    TypedHeader,
};
use axum_extra::extract::Query;
use calamine::{open_workbook, Range, Reader, Xlsx};

use log::{error, info};
use tempfile::TempDir;

use uuid::Uuid;
use walkdir::WalkDir;

use crate::{
    create::create_excel_file,
    find::{check_if_missing_title, search_excel_file, ExcelData},
    AppState,
};

pub async fn index() -> Html<&'static str> {
    return Html(std::include_str!("../assets/index.html"));
}

#[derive(Template)]
#[template(path = "template.html")]
struct MyTemplate<'a> {
    titles: Vec<&'a str>,
}

#[debug_handler]
pub async fn upload(
    State(state_original): State<AppState>,
    mut payload: Multipart,
) -> impl IntoResponse {
    info!("{:?}", state_original.clone());
    let id = Uuid::new_v4();

    let temp_dir = TempDir::new()
        .expect("Failed to create temp dir")
        .into_path();

    state_original
        .state
        .lock()
        .unwrap()
        .insert(id, temp_dir.clone());

    while let Some(field) = payload.next_field().await.unwrap() {
        let mut field = field;

        let file_name = field.file_name().unwrap_or("file.xlsx");

        // info!("file found: {:?}", file_name);

        let file_path = temp_dir.join(file_name);

        if let Some(parent_dir) = Path::new(&file_path).parent() {
            // Create the directory if it doesn't exist
            if !parent_dir.exists() {
                if let Err(err) = fs::create_dir_all(parent_dir) {
                    eprintln!("Failed to create directory: {}", err);
                }
            }
        }

        let mut is_zip = false;
        if file_name.ends_with(".zip") {
            is_zip = true;
        }

        info!("{:?}", file_path);

        // Write the file to the temporary directory
        let mut file = fs::File::create(&file_path).unwrap();

        while let Some(chunk) = field.chunk().await.unwrap() {
            let data = chunk;
            file.write_all(&data).unwrap();
        }

        if is_zip {
            info!("found zip file");
            let mut f = OpenOptions::new()
                .read(true)
                .write(true)
                .open(file_path)
                .unwrap();
            let mut buffer = Vec::new();
            // read the whole file
            f.read_to_end(&mut buffer).unwrap();
            zip_extract::extract(Cursor::new(buffer), &temp_dir, false).unwrap();
        }
    }

    let all_titles = generate_index_temp(temp_dir);

    let borrowed_titles = all_titles.iter().map(|s| s.as_str()).collect();

    let template = MyTemplate {
        titles: borrowed_titles,
    };

    info!("GENERATE INDEX... DONE");
    return Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "text/html; charset=utf-8")
        .header("SET-COOKIE", format!("uuid={}; SameSite=None; Secure", id))
        .body(template.render().unwrap())
        .unwrap();
}

pub fn generate_index_temp(path: PathBuf) -> Vec<String> {
    let mut highest_row_number = 0;
    let mut sheet_with_the_highest_row_number = Vec::new();
    let mut title_range_of_path_with_highest_row_number: ((u32, u32), (u32, u32)) =
        ((0, 0), (0, 0));

    for entry in WalkDir::new(path.clone()) {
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
                                    let title_new = sheet
                                        .get_value(title_cell)
                                        .unwrap()
                                        .as_string()
                                        .unwrap()
                                        .replace("\r", "")
                                        .replace("\n", "");
                                    if !all_titles.contains(&title_new) {
                                        all_titles.push(title_new);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    return all_titles;
}

#[debug_handler]
pub async fn scrape_excel(
    State(state_original): State<AppState>,
    TypedHeader(cookie): TypedHeader<Cookie>,
    Query(excel_data): Query<ExcelData>,
) -> impl IntoResponse {
    let id = cookie
        .get("uuid")
        .unwrap()
        .parse::<Uuid>()
        .expect("Unable to parse uuid");

    let temp_path = state_original
        .state
        .lock()
        .unwrap()
        .get_key_value(&id)
        .unwrap()
        .1
        .clone();

    info!("{:?}", excel_data.data);

    let mut file_number = 0;

    let mut output_rows: Vec<Vec<String>> = Vec::new();

    let mut output_titles: Vec<String> = Vec::new();

    for entry in WalkDir::new(temp_path.clone()) {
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

    // remove duplicates

    let mut set = HashSet::new();
    let mut output_titles_no_duplicates = Vec::new();

    for item in output_titles {
        if set.insert(item.clone()) {
            output_titles_no_duplicates.push(item.clone());
        }
    }

    output_rows.insert(0, output_titles_no_duplicates);

    info!("{:?}", output_rows);

    // returns (output_file, output_filename) where output_file: Vec<u8>
    let output = create_excel_file(output_rows, excel_data.data.clone());

    info!("Generating output file...");

    //----------------------------------------------------Download file-----------------------------------------------------------------

    // Attempt

    let body: Vec<u8> = output.0;

    let headers = [
        (header::CONTENT_TYPE, "application/zip; charset=utf-8"),
        (
            header::CONTENT_DISPOSITION,
            &("attachment; filename=\"".to_owned() + &output.1 + "\""),
        ),
    ];

    return (headers, body).into_response();

    // Attempt

    // let bytes = Bytes::from(output.0);
    // let body = Full::new(bytes);

    // return Response::builder()
    //     .status(StatusCode::OK)
    //     .header(
    //         "Content-Disposition",
    //         format!("attachment; filename=\"{}\"", output.1),
    //     )
    //     .header("Content-Type", "application/zip; charset=utf-8")
    //     .body(body)
    //     .unwrap();

    // Attempt

    // let filename = output.1.clone();

    // let file = match tokio::fs::File::open(filename).await {
    //     Ok(file) => file,
    //     Err(err) => return Err((StatusCode::NOT_FOUND, format!("File not found: {}", err))),
    // };

    // // convert the `AsyncRead` into a `Stream`
    // let stream = ReaderStream::new(file);
    // // convert the `Stream` into an `axum::body::HttpBody`
    // let body = StreamBody::new(stream);

    // return Ok(Response::builder()
    //     .status(StatusCode::OK)
    //     .header(
    //         "Content-Disposition",
    //         format!("attachment; filename=\"{}\"", output.1),
    //     )
    //     .header("Content-Type", "application/zip; charset=utf-8")
    //     .body(body)
    //     .unwrap());

    // Attempt

    // let stream = futures::stream::once(async move { Result::<_, std::io::Error>::Ok(output.0) });

    // let body = Body::wrap_stream(stream);

    // return Response::builder()
    //     .status(StatusCode::OK)
    //     .header(
    //         "Content-Disposition",
    //         format!("attachment; filename={}", output.1),
    //     )
    //     .header(
    //         "Content-Type",
    //         "application/zip; charset=utf-8",
    //     )
    //     .body(body)
    //     .unwrap();
}
