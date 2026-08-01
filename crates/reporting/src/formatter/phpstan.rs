use std::collections::BTreeMap;
use std::io::Write;

use serde::Serialize;

use mago_database::DatabaseReader;
use mago_database::ReadDatabase;
use mago_database::file::HasFileId;

use crate::IssueCollection;
use crate::error::ReportingError;
use crate::formatter::Formatter;
use crate::formatter::FormatterConfig;

/// Formatter that outputs issues in the shape PHPStan's `--error-format=json` produces.
///
/// The point is not to imitate another tool for its own sake. A great deal of tooling already reads
/// that shape: CI annotators, review-comment bots, editor integrations, baseline generators. Emitting
/// it means those keep working when a project moves analysis here, without each of them needing to
/// learn a second format.
///
/// The mapping is deliberately narrow. PHPStan reports errors against files, so each issue with a
/// primary annotation becomes one message under its file's absolute path, keyed the way PHPStan keys
/// it, and anything without a location becomes a top-level error, which is where PHPStan puts the
/// failures that are not about a particular file.
pub(crate) struct PhpstanFormatter;

#[derive(Serialize)]
struct Report {
    totals: Totals,
    files: BTreeMap<String, FileErrors>,
    errors: Vec<String>,
}

#[derive(Serialize)]
struct Totals {
    errors: usize,
    file_errors: usize,
}

#[derive(Serialize)]
struct FileErrors {
    errors: usize,
    messages: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct Diagnostic {
    message: String,
    line: u32,
    /// Always true: everything reported here can be silenced by the usual mechanisms.
    ignorable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier: Option<String>,
}

impl Formatter for PhpstanFormatter {
    fn format(
        &self,
        writer: &mut dyn Write,
        issues: &IssueCollection,
        database: &ReadDatabase,
        config: &FormatterConfig,
    ) -> Result<(), ReportingError> {
        let mut files: BTreeMap<String, FileErrors> = BTreeMap::new();
        let mut errors = Vec::new();

        // `sortable: false` because this format orders itself: files by path through the `BTreeMap`,
        // messages by line below. It ignores `--sort` deliberately, since anything keying off this
        // shape wants one canonical order rather than a switchable one. That is not the same as the
        // formatters which pass `false` and then impose no order of their own.
        for issue in crate::formatter::utils::filter_issues(issues, config, false) {
            let Some(annotation) = issue.primary_annotation() else {
                errors.push(issue.message.clone());

                continue;
            };

            let file = database.get_ref(&annotation.span.file_id())?;
            // PHPStan keys by the path it was given, so prefer the real one and fall back to the
            // logical name for anything synthetic.
            let key = file
                .path
                .as_ref()
                .map_or_else(|| String::from_utf8_lossy(&file.name).into_owned(), |path| path.display().to_string());

            files.entry(key).or_insert_with(|| FileErrors { errors: 0, messages: Vec::new() }).messages.push(
                Diagnostic {
                    message: issue.message.clone(),
                    line: file.line_number(annotation.span.start.offset) + 1,
                    ignorable: true,
                    identifier: issue.code.clone(),
                },
            );
        }

        let mut file_errors = 0;
        for entry in files.values_mut() {
            entry
                .messages
                .sort_by(|left, right| left.line.cmp(&right.line).then_with(|| left.message.cmp(&right.message)));
            entry.errors = entry.messages.len();
            file_errors += entry.errors;
        }

        let report = Report { totals: Totals { errors: errors.len(), file_errors }, files, errors };

        serde_json::to_writer(writer, &report)?;

        Ok(())
    }
}
