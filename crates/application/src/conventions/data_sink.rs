//! Derives the check data of the files a scan analyses and keeps it (ADR 0303).

use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_codes::Coded;
use codeskimr_domain::{FolderPath, ProjectId};

use super::data_store::{CheckDataStore, DataRow};
use super::file_data::FileCheckData;
use crate::consts::LOG_CHECK_DATA_NOT_KEPT;
use crate::ports::{FileFacts, SourceText};

/// What a scan needs to keep the check data of the files it analyses: the store, the source for
/// the marks of a reasoned exemption, and the key of the analysis (what the data depends on
/// besides the content of a file).
pub struct CheckDataSink {
    store: Arc<dyn CheckDataStore>,
    text: Arc<dyn SourceText>,
    key: String,
}

impl CheckDataSink {
    /// A sink that writes to `store` under `key` and reads the marks through `text`.
    #[must_use]
    pub fn new(store: Arc<dyn CheckDataStore>, text: Arc<dyn SourceText>, key: String) -> Self {
        Self { store, text, key }
    }

    /// The batch of one analyze stage: every scan has its own, so that two scans at the same time
    /// never write each other's rows.
    pub(crate) fn batch(&self) -> CheckDataBatch<'_> {
        CheckDataBatch {
            sink: self,
            rows: Mutex::new(Vec::new()),
        }
    }
}

/// The check data that the workers of one analyze stage have derived so far.
pub(crate) struct CheckDataBatch<'a> {
    sink: &'a CheckDataSink,
    rows: Mutex<Vec<DataRow>>,
}

impl CheckDataBatch<'_> {
    /// Derives the data of an analysed file; called by the workers.
    pub(crate) fn derive(&self, root: &FolderPath, facts: &FileFacts) {
        let data = FileCheckData::of(
            &facts.file.path,
            facts,
            Some((self.sink.text.as_ref(), root)),
        );
        let row = (
            facts.file.path.clone(),
            facts.file.content_hash.clone(),
            data,
        );
        self.rows
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(row);
    }

    /// Writes the rows for `project` in one go. A failure is logged and nothing more: the files
    /// have no row and the convention step analyses them itself.
    pub(crate) fn keep(self, project: ProjectId) {
        let rows = self
            .rows
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        if rows.is_empty() {
            return;
        }
        if let Err(error) = self
            .sink
            .store
            .save_check_data(project, &self.sink.key, &rows)
        {
            tracing::warn!(
                event = LOG_CHECK_DATA_NOT_KEPT,
                code = error.code().id(),
                files = rows.len()
            );
        }
    }
}
