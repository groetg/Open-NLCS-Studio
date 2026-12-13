#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NlcsError {
    #[error("{0} CSV has no header row (empty file?)")]
    EmptyDocument(String),
    #[error("{0} CSV is missing expected column '{1}'")]
    MissingColumn(String, String),
    #[error("could not read {0}: {1}")]
    Io(String, String),
}
