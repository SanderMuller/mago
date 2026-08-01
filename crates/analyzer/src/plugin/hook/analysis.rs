//! Whole-run analysis hook.
//!
//! Every other hook fires per file, which makes collector-style rules impossible: rules like
//! "this public method is never called" cannot decide anything until the last file has been seen,
//! and a plugin has no position to report from once that is true.
//!
//! A plugin can already accumulate across files in its own state, and an annotation whose span
//! belongs to another file is attributed correctly, so the only missing primitive was a callback
//! that fires once after all files are analysed. This is it.
//!
//! It also hands over [`SymbolReferences`], the reference graph the analyzer builds for incremental
//! invalidation. For the whole unused-symbol family that turns "accumulate, then reason" into a
//! direct query.

use mago_codex::metadata::CodebaseMetadata;
use mago_codex::reference::SymbolReferences;
use mago_reporting::Issue;

use crate::code::IssueCode;
use crate::plugin::hook::HookResult;
use crate::plugin::provider::Provider;

/// What an [`AnalysisHook`] can see and do once analysis is complete.
pub struct AnalysisHookContext<'ctx> {
    codebase: &'ctx CodebaseMetadata,
    symbol_references: &'ctx SymbolReferences,
    reported_issues: Vec<Issue>,
}

impl<'ctx> AnalysisHookContext<'ctx> {
    #[must_use]
    pub fn new(codebase: &'ctx CodebaseMetadata, symbol_references: &'ctx SymbolReferences) -> Self {
        Self { codebase, symbol_references, reported_issues: Vec::new() }
    }

    /// The fully populated codebase, every file having been analysed.
    #[must_use]
    pub fn codebase(&self) -> &'ctx CodebaseMetadata {
        self.codebase
    }

    /// The reference graph: which symbols reference which, in bodies and in signatures.
    #[must_use]
    pub fn symbol_references(&self) -> &'ctx SymbolReferences {
        self.symbol_references
    }

    /// Report an issue. Its annotations may point at any file, not just one being analysed.
    ///
    /// A code the plugin set on the issue is kept, as everywhere else; the argument is the fallback.
    pub fn report(&mut self, code: IssueCode, issue: Issue) {
        let issue = if issue.code.is_some() { issue } else { issue.with_code(code.to_string()) };

        self.reported_issues.push(issue);
    }

    /// Drains what the hooks reported, for the caller to fold into the final result.
    #[must_use]
    pub fn take_issues(&mut self) -> Vec<Issue> {
        std::mem::take(&mut self.reported_issues)
    }
}

/// Hook trait for reacting to the completed analysis of the whole project.
pub trait AnalysisHook: Provider {
    /// Called once, after every file has been analysed.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] if the underlying plugin implementation propagates one.
    fn after_analysis(&self, _context: &mut AnalysisHookContext<'_>) -> HookResult<()> {
        Ok(())
    }
}
