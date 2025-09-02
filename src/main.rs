use clap::Parser;
use std::fs::File;
use std::io::{self, Read};
use std::process;

mod choice;
mod config;
mod error;
mod escape;
mod opt;
mod parse;
mod parse_error;
mod reader;
mod result;
mod writeable;
mod writer;

use config::Config;
use error::Error;
use opt::Opt;
use reader::{ProgressReporter, SimpleProgressReporter};
use result::Result;
use writer::WriteReceiver;

fn main() {
    let opt = Opt::parse();

    let stdout = io::stdout();
    let lock = stdout.lock();

    // Use BufWriter for all cases to optimize throughput
    let exit_result = main_generic(opt, &mut io::BufWriter::new(lock));

    match exit_result {
        Ok(()) => (),
        Err(err) => {
            match err {
                Error::Io(e) => {
                    if e.kind() == io::ErrorKind::BrokenPipe {
                        // BrokenPipe means whoever is reading the output hung up, we should
                        // gracefully exit
                    } else {
                        eprintln!("Failed to write to output: {e}");
                    }
                }
                e => eprintln!("Error: {e}"),
            }
        }
    }
}

fn main_generic<W: WriteReceiver>(opt: Opt, handle: &mut W) -> Result<()> {
    let config = Config::new(opt);

    let read = config.opt.input.as_ref().map_or_else(
        || Box::new(io::stdin()) as Box<dyn Read>,
        |f| match File::open(f) {
            Ok(fh) => Box::new(fh) as Box<dyn Read>,
            Err(e) => {
                eprintln!("Failed to open file: {e}");
                // exit code of 3 means failure to open input file
                process::exit(3);
            }
        },
    );

    let mut reader = reader::BufReader::with_capacity(read, config.opt.buffer_size);
    let mut buffer = String::with_capacity(1024); // Pre-allocate reasonable line buffer

    // Setup progress reporting
    let mut progress_reporter: Option<SimpleProgressReporter> =
        config.opt.progress.map(SimpleProgressReporter::new);

    while let Some(line_result) = reader.read_line(&mut buffer) {
        match line_result {
            Ok(l) => {
                // trim end to remove newline or CRLF on windows
                let l = l.trim_end();

                let choice_iter = &mut config.choices.iter().peekable();

                while let Some(choice) = choice_iter.next() {
                    choice.print_choice(l, &config, handle)?;
                    if choice_iter.peek().is_some() {
                        handle.write_separator(&config)?;
                    }
                }

                handle.write_all(b"\n")?;

                // Flush after each line if requested
                if config.opt.flush_lines {
                    handle.flush()?;
                }

                // Report progress if configured
                if let Some(ref mut reporter) = progress_reporter {
                    reporter.report_progress(reader.lines_processed());
                }
            }
            Err(e) => {
                eprintln!("Failed to read line: {e}");
                // Continue processing other lines rather than exiting
            }
        }
    }

    // Final flush
    handle.flush()?;

    // Final progress report
    if let Some(ref mut _reporter) = progress_reporter {
        eprintln!(
            "Processing complete. Total lines: {}",
            reader.lines_processed()
        );
    }

    Ok(())
}
