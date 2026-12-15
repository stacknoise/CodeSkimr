//! The page of an HTML export: where it comes from and how the data goes into it (blueprint 10.2,
//! ADR 0090).

use std::fs;
use std::path::Path;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;

use crate::consts::{
    EXPORT_BUNDLE_DIR, EXPORT_BUNDLE_FILE, EXPORT_DATA_PLACEHOLDER, EXPORT_ESCAPE,
    EXPORT_ESCAPED_CHAR, EXPORT_PATH_SEPARATOR,
};

/// The files of the UI that are part of the program: path below the UI folder and content.
pub type Embedded = &'static [(&'static str, &'static [u8])];

/// The export page: from the UI folder if there is one, else from the files in the program.
///
/// # Errors
/// `EXP-201` if the page is in neither place or cannot be read.
pub fn page_from(dir: Option<&Path>, embedded: Embedded) -> Result<String, CodedError> {
    let missing = || CodedError::new(ErrorCode::ExportBundleMissing);
    let Some(dir) = dir else {
        let name = [EXPORT_BUNDLE_DIR, EXPORT_BUNDLE_FILE].join(EXPORT_PATH_SEPARATOR);
        let (_, bytes) = embedded
            .iter()
            .find(|(path, _)| *path == name)
            .ok_or_else(missing)?;
        return String::from_utf8(bytes.to_vec()).map_err(|_| missing());
    };
    let file = dir.join(EXPORT_BUNDLE_DIR).join(EXPORT_BUNDLE_FILE);
    fs::read_to_string(file).map_err(|_| missing())
}

/// Puts the data into the page, in the one place the page keeps for it. The data is JSON inside
/// a script element, so `<` is written as an escape: no text of the project can end the element.
///
/// # Errors
/// `EXP-201` if the page has no such place or more than one.
pub fn embed(page: &str, data: &str) -> Result<String, CodedError> {
    if page.matches(EXPORT_DATA_PLACEHOLDER).count() != 1 {
        return Err(CodedError::new(ErrorCode::ExportBundleMissing));
    }
    let safe = data.replace(EXPORT_ESCAPED_CHAR, EXPORT_ESCAPE);
    Ok(page.replace(EXPORT_DATA_PLACEHOLDER, &safe))
}

#[cfg(test)]
mod tests {
    use codeskimr_codes::Coded;

    use super::*;

    #[test]
    fn the_data_takes_the_place_the_page_keeps() {
        let page = format!("<script>{EXPORT_DATA_PLACEHOLDER}</script>");
        let html = embed(&page, "{\"a\":1}").unwrap();
        assert_eq!(html, "<script>{\"a\":1}</script>");
    }

    #[test]
    fn text_of_the_project_cannot_end_the_script_element() {
        let page = format!("<script>{EXPORT_DATA_PLACEHOLDER}</script>");
        let html = embed(&page, "{\"doc\":\"</script><b>\"}").unwrap();
        assert_eq!(html.matches("</script>").count(), 1);
        assert!(html.contains("\\u003c/script>\\u003cb>"));
    }

    #[test]
    fn a_page_without_a_place_for_the_data_is_refused() {
        let error = embed("<html></html>", "{}").unwrap_err();
        assert_eq!(error.code(), ErrorCode::ExportBundleMissing);
        let twice = format!("{EXPORT_DATA_PLACEHOLDER}{EXPORT_DATA_PLACEHOLDER}");
        assert_eq!(
            embed(&twice, "{}").unwrap_err().code(),
            ErrorCode::ExportBundleMissing
        );
    }
}
