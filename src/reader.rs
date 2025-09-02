use std::io::{self, prelude::*};

#[allow(dead_code)]
pub struct BufReader<R> {
    reader: io::BufReader<R>,
    lines_read: u64,
    buffer_size: usize,
}

impl<R: Read> BufReader<R> {
    pub fn _new(f: R) -> Self {
        Self::with_capacity(f, 8192)
    }

    pub fn with_capacity(f: R, buffer_size: usize) -> Self {
        Self {
            reader: io::BufReader::with_capacity(buffer_size, f),
            lines_read: 0,
            buffer_size,
        }
    }

    pub fn read_line<'buf>(
        &mut self,
        buffer: &'buf mut String,
    ) -> Option<io::Result<&'buf mut String>> {
        buffer.clear();

        match self.reader.read_line(buffer) {
            Ok(0) => None,
            Ok(_) => {
                self.lines_read += 1;
                Some(Ok(buffer))
            }
            Err(e) => Some(Err(e)),
        }
    }

    pub const fn lines_processed(&self) -> u64 {
        self.lines_read
    }

    // pub fn buffer_size(&self) -> usize {
    //     self.buffer_size
    // }
}

pub trait ProgressReporter {
    fn report_progress(&mut self, lines_processed: u64);
}

pub struct SimpleProgressReporter {
    last_reported: u64,
    report_interval: u64,
}

impl SimpleProgressReporter {
    #[must_use]
    pub const fn new(report_interval: u64) -> Self {
        Self {
            last_reported: 0,
            report_interval,
        }
    }
}

impl ProgressReporter for SimpleProgressReporter {
    fn report_progress(&mut self, lines_processed: u64) {
        if lines_processed.saturating_sub(self.last_reported) >= self.report_interval {
            eprintln!("Processed {lines_processed} lines");
            self.last_reported = lines_processed;
        }
    }
}
