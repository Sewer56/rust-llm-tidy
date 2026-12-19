//! Structured findings and changes returned by processing operations.

pub use change::{Change, ChangeKind};
use core::fmt;
pub use diagnostic::{Diagnostic, Severity};
pub use file_report::FileReport;
pub use run_report::{PostProcessFailure, RunReport};
pub use source_report::SourceReport;

mod change;
pub mod diagnostic;
mod file_report;
mod run_report;
mod source_report;

fn write_message(
    f: &mut fmt::Formatter<'_>,
    message: &str,
    kind: &str,
    name: Option<&str>,
) -> fmt::Result {
    match name {
        Some(name) => write!(f, "{message} ({kind} `{name}`)"),
        None => write!(f, "{message} ({kind})"),
    }
}
