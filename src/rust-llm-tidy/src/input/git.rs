//! Discover changed files across the current Git repository.

use anyhow::{Context, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Collect staged, unstaged and non-ignored untracked files.
///
/// # Arguments
///
/// - `exts`: extensions without a leading dot, matched case-insensitively (ASCII)
/// - `exclude_license_documents`: skip conventional license documents
///
/// # Returns
///
/// Sorted, unique absolute paths to existing files matching `exts`.
///
/// # Errors
///
/// [`anyhow::Error`] if Git cannot start, find the root or list changed files.
///
/// # Remarks
///
/// Git output uses lossy UTF-8 decoding, so non-UTF-8 paths may not resolve.
pub fn changed_files(
    exts: &[&str],
    exclude_license_documents: bool,
) -> anyhow::Result<Vec<PathBuf>> {
    let root = git_stdout(None, &["rev-parse", "--show-toplevel"])?;
    let root = Path::new(root.trim());
    let mut paths = Vec::new();

    // Run at the root because `ls-files --others` only searches below its cwd.
    // `-z` keeps whitespace and embedded newlines in file names intact.
    let commands: &[&[&str]] = &[
        &[
            "diff",
            "--no-relative",
            "--name-only",
            "--diff-filter=ACMR",
            "-z",
        ],
        &[
            "diff",
            "--no-relative",
            "--cached",
            "--name-only",
            "--diff-filter=ACMR",
            "-z",
        ],
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "--full-name",
            "-z",
        ],
    ];
    for args in commands {
        let output = git_stdout(Some(root), args)?;
        for name in output.split('\0').filter(|name| !name.is_empty()) {
            let path = root.join(name);
            if super::matches_input(&path, exts, exclude_license_documents) && path.is_file() {
                paths.push(path);
            }
        }
    }

    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn git_stdout(cwd: Option<&Path>, args: &[&str]) -> anyhow::Result<String> {
    let mut command = Command::new("git");
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }

    let out = command
        .args(args)
        .output()
        .with_context(|| "failed to run `git` (is it installed and on PATH?)")?;
    if !out.status.success() {
        bail!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }

    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
