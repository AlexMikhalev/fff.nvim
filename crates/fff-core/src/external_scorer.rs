use crate::types::FileItem;

/// Pluggable scorer for applying custom scoring logic to file search results.
///
/// Implement this trait to inject domain-specific boosting (e.g. knowledge-graph
/// term matching) into fff-search scoring.
pub trait ExternalScorer: Send + Sync {
    /// Score a file based on custom criteria.
    /// The returned value is added to the fuzzy `Score::total`.
    fn score(&self, file: &FileItem) -> i32;
}
