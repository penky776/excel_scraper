use axum::response::{Html, IntoResponse};
use axum_extra::extract::Query;
use regex::Regex;
use walkdir::WalkDir;

use crate::model::ExcelData;

pub async fn home() -> Html<&'static str> {
    return Html(std::include_str!("../assets/home.html"));
}

pub async fn genrate_index() {
    // TODO
}

pub async fn scrape_excel(Query(excel_data): Query<ExcelData>) -> impl IntoResponse {
    let excel_file_pattern = Regex::new(r"\.(xlsx|xls)$").unwrap();

    eprintln!("{:?}", excel_data.data);

    for entry in WalkDir::new(excel_data.dir_path) {
        if let Ok(entry) = entry {
            let path = entry.path();

            // Check if the file has a valid extension
            if path.is_file() {
                if let Some(extension) = path.extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if excel_file_pattern.is_match(extension_str) {
                        // TODO
                    } else {
                        println!("Ignoring non-Excel file: {:?}", path);
                    }
                }
            }
        }
    }
}
