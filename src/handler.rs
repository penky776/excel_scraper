use axum::response::{Html, IntoResponse};
use axum_extra::extract::Query;
use walkdir::WalkDir;

use crate::{
    create::create_excel_file,
    find::{search_excel_file, ExcelData},
};

pub async fn home() -> Html<&'static str> {
    return Html(std::include_str!("../assets/home.html"));
}

pub async fn genrate_index() {
    // TODO
}

pub async fn scrape_excel(Query(excel_data): Query<ExcelData>) -> impl IntoResponse {
    eprintln!("{:?}", excel_data.data);

    let mut file_number = 0;

    let mut output_rows: Vec<Vec<String>> = Vec::new();

    let mut output_titles: Vec<String> = Vec::new();

    for entry in WalkDir::new(excel_data.dir_path.clone()) {
        if let Ok(entry) = entry {
            // Check if the file has a valid extension
            if entry.path().is_file() {
                if let Some(extension) = entry.path().extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if extension_str == "xls" || extension_str == "xlsx" {
                        eprintln!("Searching excel file: {:?}", entry.path());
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
                                eprintln!("Something went wrong...")
                            }
                        }
                    } else {
                        eprintln!("Ignoring non-Excel file: {:?}", entry.path());
                    }
                }
            }
        }
    }

    output_rows.insert(0, output_titles);
    eprintln!("{:?}", output_rows);
    create_excel_file(output_rows);
}
