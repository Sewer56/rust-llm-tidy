//! Specialized always-hoist implementation for the threshold of one.
//!
//! Unlike the configurable counted path, this path records parsed link spans
//! once, keys candidates only by label, and rewrites directly from those
//! spans.
//!
//! It avoids pair-count hashing, a second parse, pair-set lookups, per-line
//! output allocations, and separate line-ending scans.

use self::rewrite::{
    append_definition, blank_line_prefix, needs_blank_before_defs, replacement_pair,
};
use super::scan::{definition_text, inline_links, line_segments, step_fence};
use crate::rules::transform::tables::{split_terminator, strip_comment_prefix};
use memchr::memmem;
use smallvec::SmallVec;
use std::borrow::Cow;

pub(super) mod rewrite;

const NO_BLOCK: usize = usize::MAX;

/// What [`rewrite_doc`] will write: which labels to hoist, the per-block
/// definition ranges, and the exact size of the rewritten document.
struct DocPlan {
    hoisted: SmallVec<[usize; 16]>,
    definitions: SmallVec<[usize; 24]>,
    capacity: usize,
}

struct Scan<'a> {
    candidates: Candidates<'a>,
    occurrences: Occurrences,
    blocks: DocBlocks<'a>,
    doc_context: bool,
    line_ending: &'static str,
}

type Candidates<'a> = SmallVec<[Candidate<'a>; 16]>;

type DocBlocks<'a> = SmallVec<[DocBlock<'a>; 2]>;

type Occurrences = SmallVec<[Occurrence; 24]>;

struct Candidate<'a> {
    text: &'a str,

    /// First inline URL for this label. `None` means a pre-existing definition
    /// was seen, making every occurrence ineligible.
    url: Option<&'a str>,

    occurrences: usize,
    last_block: usize,
}

struct DocBlock<'a> {
    prefix: &'a str,
    end: usize,
    definition_start: usize,
    definition_end: usize,

    /// Whether a blank comment line must precede this block's definitions.
    /// Decided while sizing the output, reused when writing it.
    needs_blank: bool,
}

struct Occurrence {
    end: usize,
    candidate: usize,
    block: usize,
}

impl Occurrence {
    #[inline]
    fn write_reference(&self, output: &mut String, input: &str, scan: &Scan<'_>, last: &mut usize) {
        if let Some(url) = scan.candidates[self.candidate].url {
            // Keep everything through `[label]` and skip only `(url)`.
            let label_end = self.end - url.len() - 2;
            output.push_str(&input[*last..label_end]);
            *last = self.end;
        }
    }
}

/// Hoist every eligible inline link while parsing each occurrence only once.
pub(super) fn fix_links_one<'a>(
    input: &'a str,
    prefixes: &[&str],
) -> (Cow<'a, str>, Vec<(String, String)>) {
    // Every accepted inline shape has its closing bracket immediately followed
    // by `(`. This rejects link-free and reference-only input in one scan.
    if memmem::find(input.as_bytes(), b"](").is_none() {
        return (Cow::Borrowed(input), Vec::new());
    }

    let scan = scan(input, prefixes);
    if scan.doc_context {
        rewrite_doc(input, scan)
    } else {
        rewrite_markdown(input, scan)
    }
}

/// Rewrite only comment-block occurrences and insert definitions at each using
/// block's end. Saved block and occurrence indices make this a linear merge.
fn rewrite_doc<'a>(input: &'a str, mut scan: Scan<'a>) -> (Cow<'a, str>, Vec<(String, String)>) {
    let plan = plan_doc(input, &mut scan);
    if plan.hoisted.is_empty() {
        return (Cow::Borrowed(input), Vec::new());
    }

    let output = write_doc(input, &scan, &plan);
    let mut pairs = Vec::with_capacity(plan.hoisted.len());
    for &index in &plan.hoisted {
        let candidate = &scan.candidates[index];
        let url = candidate.url.expect("hoisted link has an inline URL");
        pairs.push(replacement_pair(candidate.text, url));
    }

    (Cow::Owned(output), pairs)
}

/// Rewrite document-scoped Markdown links by copying gaps between saved spans.
fn rewrite_markdown<'a>(input: &'a str, scan: Scan<'a>) -> (Cow<'a, str>, Vec<(String, String)>) {
    // Size references and definitions before allocating.
    let mut capacity = input.len();
    let mut selected = 0;
    if !input.ends_with('\n') {
        capacity += scan.line_ending.len();
    }

    for candidate in &scan.candidates {
        if let Some(url) = candidate.url {
            selected += 1;
            capacity -= candidate.occurrences * (url.len() + 2);
            capacity += candidate.text.len() + url.len() + 4 + scan.line_ending.len();
        }
    }

    if selected == 0 {
        return (Cow::Borrowed(input), Vec::new());
    }

    let mut output = String::with_capacity(capacity);
    let mut last = 0usize;
    for occurrence in &scan.occurrences {
        occurrence.write_reference(&mut output, input, &scan, &mut last);
    }

    output.push_str(&input[last..]);
    if !output.ends_with('\n') {
        output.push_str(scan.line_ending);
    }

    // A definition cannot interrupt a paragraph.
    if needs_blank_before_defs(&output, "") {
        capacity += scan.line_ending.len();
        output.push_str(scan.line_ending);
    }

    let mut pairs = Vec::with_capacity(selected);
    for candidate in &scan.candidates {
        if let Some(url) = candidate.url {
            append_definition(&mut output, "", candidate.text, url, scan.line_ending);
            pairs.push(replacement_pair(candidate.text, url));
        }
    }

    debug_assert_eq!(output.len(), capacity);
    (Cow::Owned(output), pairs)
}

/// Decide what to rewrite and how large the output will be. Records each
/// block's definition range and blank-line decision in `scan` so writing stays
/// a pure merge.
fn plan_doc(input: &str, scan: &mut Scan<'_>) -> DocPlan {
    let mut plan = DocPlan {
        hoisted: SmallVec::new(),
        definitions: SmallVec::new(),
        capacity: input.len(),
    };

    // Plan per-block definitions and output size.
    for occurrence in &scan.occurrences {
        if occurrence.block == NO_BLOCK {
            continue;
        }

        let candidate = &mut scan.candidates[occurrence.candidate];
        let url = match candidate.url {
            Some(url) => url,
            None => continue,
        };

        plan.capacity -= url.len() + 2;

        if candidate.last_block == NO_BLOCK {
            // Report each label once.
            plan.hoisted.push(occurrence.candidate);
        }

        // Add one definition per label per block.
        if candidate.last_block == occurrence.block {
            continue;
        }

        candidate.last_block = occurrence.block;
        let block = &mut scan.blocks[occurrence.block];
        if block.definition_start == block.definition_end {
            block.definition_start = plan.definitions.len();
        }

        plan.definitions.push(occurrence.candidate);
        block.definition_end = plan.definitions.len();
        plan.capacity +=
            block.prefix.len() + candidate.text.len() + url.len() + 4 + scan.line_ending.len();
    }

    for block in &mut scan.blocks {
        if block.definition_start == block.definition_end {
            continue;
        }

        let before = &input[..block.end];
        if !before.ends_with('\n') {
            plan.capacity += scan.line_ending.len();
        }

        block.needs_blank = needs_blank_before_defs(before, block.prefix);
        if block.needs_blank {
            plan.capacity += blank_line_prefix(block.prefix).len() + scan.line_ending.len();
        }
    }

    plan
}

/// Write the planned rewrite by merging ordered occurrences and blocks in one
/// pass. The output holds exactly `plan.capacity` bytes.
fn write_doc(input: &str, scan: &Scan<'_>, plan: &DocPlan) -> String {
    let mut output = String::with_capacity(plan.capacity);
    let mut last = 0usize;
    let mut occurrences = scan
        .occurrences
        .iter()
        .filter(|o| o.block != NO_BLOCK)
        .peekable();
    for (block_index, block) in scan.blocks.iter().enumerate() {
        while let Some(occurrence) = occurrences.next_if(|o| o.block == block_index) {
            occurrence.write_reference(&mut output, input, scan, &mut last);
        }

        if block.definition_start == block.definition_end {
            continue;
        }

        output.push_str(&input[last..block.end]);
        last = block.end;
        if !output.ends_with('\n') {
            output.push_str(scan.line_ending);
        }

        if block.needs_blank {
            output.push_str(blank_line_prefix(block.prefix));
            output.push_str(scan.line_ending);
        }

        for &candidate_index in &plan.definitions[block.definition_start..block.definition_end] {
            let candidate = &scan.candidates[candidate_index];
            append_definition(
                &mut output,
                block.prefix,
                candidate.text,
                candidate
                    .url
                    .expect("rewritten candidate has an inline URL"),
                scan.line_ending,
            );
        }
    }

    output.push_str(&input[last..]);
    debug_assert_eq!(output.len(), plan.capacity);
    output
}

/// Parse non-fenced inline links, existing definitions, doc blocks, and line
/// endings in one line pass. Candidate indices replace pair hashes downstream.
fn scan<'a>(input: &'a str, prefixes: &[&str]) -> Scan<'a> {
    let mut candidates = Candidates::new();
    let mut occurrences = Occurrences::new();
    let mut blocks = DocBlocks::new();
    let mut current_prefix: Option<&str> = None;
    let mut current_block = NO_BLOCK;
    let mut fence_stack = Vec::new();
    let mut doc_context = false;
    let mut crlf = 0usize;
    let mut lf = 0usize;
    for (segment_start, segment) in line_segments(input) {
        let segment_end = segment_start + segment.len();
        let (content, term) = split_terminator(segment);
        if term.len() == 2 {
            crlf += 1;
        } else if term.len() == 1 {
            lf += 1;
        }

        let (prefix, body) = strip_comment_prefix(content, prefixes);
        if prefix.is_empty() {
            current_prefix = None;
            current_block = NO_BLOCK;
        } else if current_prefix == Some(prefix) {
            if current_block != NO_BLOCK {
                blocks[current_block].end = segment_end;
            }
        } else {
            // Wait for a link before creating a doc block.
            current_prefix = Some(prefix);
            current_block = NO_BLOCK;
        }

        let fence_delimiter = step_fence(&mut fence_stack, body);
        if !prefix.is_empty() && (fence_delimiter || fence_stack.is_empty()) {
            doc_context = true;
        }

        if fence_delimiter || !fence_stack.is_empty() {
            continue;
        }

        let body_start = segment_start + prefix.len();
        if !body.contains('[') {
            continue;
        }

        if let Some(text) = definition_text(body) {
            let candidate = candidate_for_definition(text, &mut candidates);

            // Disqualify labels with existing definitions.
            candidates[candidate].url = None;
        }

        for link in inline_links(body) {
            if !prefix.is_empty() && current_block == NO_BLOCK {
                // Start a doc block at its first inline link.
                current_block = blocks.len();
                blocks.push(DocBlock {
                    prefix,
                    end: segment_end,
                    definition_start: 0,
                    definition_end: 0,
                    needs_blank: false,
                });
            }

            if let Some(candidate) = candidate_for_link(link.text, link.url, &mut candidates) {
                candidates[candidate].occurrences += 1;
                occurrences.push(Occurrence {
                    end: body_start + link.end,
                    candidate,
                    block: current_block,
                });
            }
        }
    }

    let line_ending = if crlf > 0 && crlf >= lf { "\r\n" } else { "\n" };
    Scan {
        candidates,
        occurrences,
        blocks,
        doc_context,
        line_ending,
    }
}

#[inline]
fn candidate_for_definition<'a>(text: &'a str, candidates: &mut Candidates<'a>) -> usize {
    if let Some(index) = candidates
        .iter()
        .position(|candidate| candidate.text == text)
    {
        return index;
    }

    let index = candidates.len();
    candidates.push(Candidate {
        text,
        url: None,
        occurrences: 0,
        last_block: NO_BLOCK,
    });
    index
}

#[inline]
fn candidate_for_link<'a>(
    text: &'a str,
    url: &'a str,
    candidates: &mut Candidates<'a>,
) -> Option<usize> {
    if let Some(index) = candidates
        .iter()
        .position(|candidate| candidate.text == text)
    {
        // Keep conflicting targets inline.
        return (candidates[index].url == Some(url)).then_some(index);
    }

    let index = candidates.len();
    candidates.push(Candidate {
        text,
        url: Some(url),
        occurrences: 0,
        last_block: NO_BLOCK,
    });
    Some(index)
}
