use regex::Regex;
use std::process;

use crate::choice::{Choice, ChoiceKind};
use crate::opt::Opt;
use crate::parse;

#[allow(dead_code)]
pub struct Config {
    pub opt: Opt,
    pub separator: Regex,
    pub output_separator: Box<[u8]>,
    pub choices: Vec<Choice>,
    pub streaming: StreamingConfig,
}

#[allow(dead_code)]
pub struct StreamingConfig {
    pub buffer_size: usize,
    pub progress_enabled: bool,
    pub progress_interval: u64,
    pub batch_writes: bool,
    pub large_file_threshold: u64, // Lines count to consider "large"
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            buffer_size: 8192,
            progress_enabled: false,
            progress_interval: 10000,
            batch_writes: true,
            large_file_threshold: 100_000,
        }
    }
}

impl Config {
    #[allow(clippy::if_not_else)]
    #[must_use]
    pub fn new(mut opt: Opt) -> Self {
        let choices = opt
            .choices
            .iter()
            .map(|s| parse::choice(s))
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_else(|e| {
                eprintln!("Failed to parse choices: {e}");
                process::exit(2);
            });

        // Parse output field separator if provided
        if let Some(ref separator_str) = opt.output_field_separator {
            opt.output_field_separator = Some(parse::output_field_separator(separator_str));
        }

        // Process choices for exclusive ranges and one-indexing
        let mut processed_choices = choices;
        for choice in &mut processed_choices {
            if (opt.exclusive && choice.kind == ChoiceKind::ColonRange)
                || choice.kind == ChoiceKind::RustExclusiveRange
            {
                if choice.is_reverse_range() {
                    choice.start -= 1;
                } else {
                    choice.end -= 1;
                }
            }

            if opt.one_indexed {
                if choice.start > 0 {
                    choice.start -= 1;
                }

                if choice.end > 0 {
                    choice.end -= 1;
                }
            }
        }

        let separator = match Regex::new(match &opt.field_separator {
            Some(s) => s,
            None => "[[:space:]]",
        }) {
            Ok(r) => r,
            Err(e) => {
                // Exit code of 2 means failed to compile field_separator regex
                match e {
                    regex::Error::Syntax(e) => {
                        eprintln!("Syntax error compiling regular expression: {e}");
                        process::exit(2);
                    }
                    regex::Error::CompiledTooBig(e) => {
                        eprintln!(
                            "Compiled regular expression too big: compiled size cannot exceed {e} bytes"
                        );
                        process::exit(2);
                    }
                    _ => {
                        eprintln!("Error compiling regular expression: {e}");
                        process::exit(2);
                    }
                }
            }
        };

        let output_separator = if !opt.character_wise {
            match opt.output_field_separator.clone() {
                Some(s) => s.into_boxed_str().into_boxed_bytes(),
                None => Box::new([0x20; 1]),
            }
        } else {
            match opt.output_field_separator.clone() {
                Some(s) => s.into_boxed_str().into_boxed_bytes(),
                None => Box::new([]),
            }
        };

        // Configure streaming options
        let streaming_config = StreamingConfig {
            buffer_size: opt.buffer_size,
            progress_enabled: opt.progress.is_some(),
            progress_interval: opt.progress.unwrap_or(10000),
            batch_writes: !opt.flush_lines,
            large_file_threshold: 100_000,
        };

        Self {
            opt,
            separator,
            output_separator,
            choices: processed_choices,
            streaming: streaming_config,
        }
    }

    /// Determine if this is likely a large file operation
    #[must_use]
    pub const fn _is_large_file_operation(&self) -> bool {
        self.opt.input.is_some() && self.streaming.progress_enabled
    }

    /// Get optimal batch size based on configuration
    #[must_use]
    pub const fn _get_batch_size(&self) -> usize {
        if self.streaming.batch_writes {
            self.streaming.buffer_size * 4 // 32KB default batch
        } else {
            0 // No batching
        }
    }
}
