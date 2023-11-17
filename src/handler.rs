use axum::response::{Html, IntoResponse};
use axum_extra::extract::Query;
use walkdir::WalkDir;

use crate::find::{search_excel_file, ExcelData};

pub async fn home() -> Html<&'static str> {
    return Html(std::include_str!("../assets/home.html"));
}

pub async fn genrate_index() {
    // TODO
}

pub async fn scrape_excel(Query(excel_data): Query<ExcelData>) -> impl IntoResponse {
    eprintln!("{:?}", excel_data.data);

    let mut file_number = 0;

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
                        search_excel_file(
                            excel_data.data.clone(),
                            path,
                            file_number,
                            excel_data.title.clone(),
                        )
                        .await;
                    } else {
                        eprintln!("Ignoring non-Excel file: {:?}", entry.path());
                    }
                }
            }
        }
    }
}
