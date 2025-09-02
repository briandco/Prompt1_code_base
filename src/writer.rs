use std::io::{self, BufWriter, LineWriter, Write};

use crate::config::Config;
use crate::writeable::Writeable;

/// # Errors
pub trait WriteReceiver: Write {
    /// # Errors
    fn write_choice<Wa: Writeable>(
        &mut self,
        b: Wa,
        config: &Config,
        print_separator: bool,
    ) -> io::Result<()> {
        let byte_buf = b.to_byte_buf();
        let num_bytes_written = self.write(&byte_buf)?;

        if num_bytes_written > 0 && print_separator {
            self.write_separator(config)?;
        }
        Ok(())
    }

    ///# Errors
    fn write_separator(&mut self, config: &Config) -> io::Result<()> {
        self.write(&config.output_separator).map(|_| ())
    }

    /// Batch write multiple choices at once for better performance
    /// # Errors
    fn _write_choices<Wa: Writeable, I>(&mut self, choices: I, config: &Config) -> io::Result<()>
    where
        I: Iterator<Item = Wa>,
    {
        let choices_vec: Vec<_> = choices.collect();

        if choices_vec.is_empty() {
            return Ok(());
        }

        // Write all but the last choice with separators
        for choice in &choices_vec[..choices_vec.len().saturating_sub(1)] {
            self.write_choice(*choice, config, true)?;
        }

        // Write the last choice without separator
        if let Some(last_choice) = choices_vec.last() {
            self.write_choice(*last_choice, config, false)?;
        }

        Ok(())
    }
}

impl<W: Write> WriteReceiver for BufWriter<W> {}

impl<W: Write> WriteReceiver for LineWriter<W> {}

#[allow(dead_code)]
/// High-performance writer that batches operations
pub struct BatchWriter<W: Write> {
    inner: BufWriter<W>,
    batch_size: usize,
    current_batch: Vec<u8>,
}

#[allow(dead_code)]
impl<W: Write> BatchWriter<W> {
    pub fn new(writer: W, batch_size: usize) -> Self {
        Self {
            inner: BufWriter::new(writer),
            batch_size,
            current_batch: Vec::with_capacity(batch_size),
        }
    }

    fn flush_batch(&mut self) -> io::Result<()> {
        if !self.current_batch.is_empty() {
            self.inner.write_all(&self.current_batch)?;
            self.current_batch.clear();
        }
        Ok(())
    }
}

impl<W: Write> Write for BatchWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.current_batch.len() + buf.len() > self.batch_size {
            self.flush_batch()?;
        }

        if buf.len() > self.batch_size {
            // Write large chunks directly
            self.inner.write(buf)
        } else {
            // Add to batch
            self.current_batch.extend_from_slice(buf);
            Ok(buf.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_batch()?;
        self.inner.flush()
    }
}

impl<W: Write> WriteReceiver for BatchWriter<W> {}
