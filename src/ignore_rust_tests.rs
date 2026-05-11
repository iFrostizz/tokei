// Inspired by https://github.com/ilai-deutel/kibi/blob/master/xtask/src/count_loc.rs

// SPDX-FileCopyrightText: 2020 Ilaï Deutel & Kibi Contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::utils::ext::SliceExt;
use grep_searcher::LineIter;
use serde::__private::de::IdentifierDeserializer;
use std::io::BufRead;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const INNER_ATTRIBUTE_PREFIX: &[u8] = b"#![";
const OUTER_ATTRIBUTE_PREFIX: &[u8] = b"#[";
const ATTRIBUTE_PREFIXES_TO_IGNORE: [&[u8]; 7] = [
    // Lint directives
    b"allow(",
    b"warn(",
    b"deny(",
    b"expect(",
    b"#[cfg_attr(any(windows, target_os = \"wasi\"), expect(",
    // Test-only attributes
    b"cfg_attr(test,",
    b"cfg_attr(fuzzing,",
];
const ATTRIBUTE_PREFIXES_IGNORE_REST: [&[u8]; 2] = [b"#[cfg(test)]", b"#![cfg(test)]"];

/// Filter out lines that contain lints and anything after
/// `#[cfg(test)]` attributes.
pub(crate) fn filter_lines(text: &[u8]) -> Vec<u8> {
    LineIter::new(b'\n', text)
        .filter(|line| {
            let line = line.trim_start();
            // TODO: Use strip_prefix_of when https://github.com/rust-lang/rust/issues/27721 is stabilized
            line.strip_prefix(INNER_ATTRIBUTE_PREFIX)
                .or_else(|| line.strip_prefix(OUTER_ATTRIBUTE_PREFIX))
                .is_none_or(|s| {
                    !ATTRIBUTE_PREFIXES_TO_IGNORE
                        .iter()
                        .any(|prefix| s.starts_with(prefix))
                })
        })
        .take_while(|line| {
            !ATTRIBUTE_PREFIXES_IGNORE_REST
                .iter()
                .any(|prefix| line.contains_slice(prefix))
        })
        .fold(Vec::new(), |mut acc, line| {
            acc.extend_from_slice(line);
            acc
        })
}
