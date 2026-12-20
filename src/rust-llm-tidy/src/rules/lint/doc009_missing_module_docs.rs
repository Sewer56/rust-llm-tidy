//! Shared header-writing guidance for missing Rust and Python module docs.

/// Explain useful header content without imposing extra detection criteria.
pub(crate) fn header_guidance() -> &'static str {
    super::guidance(include_str!(
        "rust/DOC009-module-file-without-top-level-docs.md"
    ))
}

#[cfg(test)]
mod tests {
    use crate::languages::LanguageBackend;
    use crate::languages::python::PythonBackend;
    use crate::rules::lint::CODE_MISSING_MODULE_DOCS;

    #[test]
    fn python_diagnostic_should_explain_why_and_suggest_supported_header_content() {
        let parsed = PythonBackend.parse("value = 1\n").unwrap();

        let diagnostics = PythonBackend.lint(&parsed);
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == CODE_MISSING_MODULE_DOCS)
            .unwrap();

        assert!(
            diagnostic
                .message
                .starts_with("module file is missing a module docstring.")
        );
        let advice = diagnostic.guidance.as_deref().unwrap();
        assert!(advice.contains("Why: A purpose-first header"));
        assert!(advice.contains("In Python, put a module docstring first"));
        assert!(advice.contains("document only supported facts"));
    }
}
