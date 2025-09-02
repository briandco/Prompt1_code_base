use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser, Clone)]
#[command(name = "choose", about = "`choose` sections from each line of files")]
#[command(allow_hyphen_values = true)]
#[allow(clippy::struct_excessive_bools)]
pub struct Opt {
    /// Choose fields by character number
    #[arg(short, long)]
    pub character_wise: bool,

    /// Activate debug mode
    #[arg(short, long)]
    #[allow(unused)]
    pub debug: bool,

    /// Use exclusive ranges, similar to array indexing in many programming languages
    #[arg(short = 'x', long)]
    pub exclusive: bool,

    /// Specify field separator other than whitespace, using Rust `regex` syntax
    #[arg(short, long)]
    pub field_separator: Option<String>,

    /// Input file
    #[arg(short, long, value_parser)]
    pub input: Option<PathBuf>,

    /// Use non-greedy field separators
    #[arg(short, long)]
    pub non_greedy: bool,

    /// Index from 1 instead of 0
    #[arg(long)]
    pub one_indexed: bool,

    /// Specify output field separator
    #[arg(short, long)]
    pub output_field_separator: Option<String>,

    /// Show progress for large files (every N lines)
    #[arg(long, value_name = "N")]
    pub progress: Option<u64>,

    /// Buffer size for file reading in bytes (default: 8192)
    #[arg(long, default_value = "8192", value_name = "SIZE")]
    pub buffer_size: usize,

    /// Flush output after each line (useful for real-time processing)
    #[arg(long)]
    pub flush_lines: bool,

    /// Fields to print. Either a, a:b, a..b, or a..=b, where a and b are integers. The beginning
    /// or end of a range can be omitted, resulting in including the beginning or end of the line,
    /// respectively. a:b is inclusive of b (unless overridden by -x). a..b is
    /// exclusive of b and a..=b is inclusive of b.
    #[arg(required = true, num_args = 1..)]
    pub choices: Vec<String>,
}
