use axum::response::{Html, IntoResponse};
use axum_extra::extract::Query;
use walkdir::WalkDir;

use crate::model::{search_excel_file, ExcelData};

pub async fn home() -> Html<&'static str> {
    return Html(std::include_str!("../assets/home.html"));
}

pub async fn genrate_index() {
    // TODO
}

pub async fn scrape_excel(Query(excel_data): Query<ExcelData>) -> impl IntoResponse {
    eprintln!("{:?}", excel_data.data);

    for entry in WalkDir::new(excel_data.dir_path.clone()) {
        if let Ok(entry) = entry {
            let path = entry.path();

            // Check if the file has a valid extension
            if path.is_file() {
                if let Some(extension) = path.extension() {
                    let extension_str = extension.to_str().unwrap_or("");
                    if extension_str == "xls" || extension_str == "xlsx" {
                        search_excel_file(
                            excel_data.data.clone(),
                            excel_data.dir_path.clone(),
                            excel_data.no_of_columns,
                        );
                    } else {
                        eprintln!("Ignoring non-Excel file: {:?}", path);
                    }
                }
            }
        }
    }
}
