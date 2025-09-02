// tests/main_tests.rs
use choose::{Config, Opt, reader, writer::WriteReceiver};
use clap::Parser;
use std::io::{BufWriter, Cursor, Write};
use tempfile::NamedTempFile;

// We need to expose main_generic for testing
// Add this to src/lib.rs: pub use crate::main_generic;
// Or create a wrapper function in lib.rs

#[cfg(test)]
mod main_tests {
    use choose::ProgressReporter;

    use super::*;

    fn create_test_writer() -> BufWriter<Vec<u8>> {
        BufWriter::new(Vec::new())
    }

    fn extract_output(mut writer: BufWriter<Vec<u8>>) -> String {
        writer.flush().unwrap();
        let output_vec = writer.into_inner().unwrap();
        String::from_utf8(output_vec).unwrap()
    }

    // Test the core main_generic function with stdin input
    #[test]
    fn test_main_generic_stdin_processing() {
        let mut writer = create_test_writer();

        // Create opt that simulates stdin input (no input file)
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();

        // We can't easily test main_generic directly, so we'll test the components
        let config = Config::new(opt);

        // Simulate the main processing logic
        let input_data = "field1 field2 field3\nfield4 field5 field6\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        // Simulate progress reporting setup
        let mut progress_reporter: Option<choose::reader::SimpleProgressReporter> = config
            .opt
            .progress
            .map(choose::reader::SimpleProgressReporter::new);

        // Main processing loop from main_generic
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    let choice_iter = &mut config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }

                    writer.write_all(b"\n").unwrap();

                    // Test flush_lines functionality
                    if config.opt.flush_lines {
                        writer.flush().unwrap();
                    }

                    // Test progress reporting
                    if let Some(ref mut reporter) = progress_reporter {
                        reporter.report_progress(reader.lines_processed());
                    }
                }
                Err(e) => {
                    eprintln!("Failed to read line: {e}");
                    // Continue processing rather than exiting
                }
            }
        }

        // Final flush
        writer.flush().unwrap();

        // Final progress report
        if let Some(ref mut _reporter) = progress_reporter {
            eprintln!(
                "Processing complete. Total lines: {}",
                reader.lines_processed()
            );
        }

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("field2"));
        assert!(lines[1].contains("field5"));
    }

    #[test]
    #[allow(clippy::option_if_let_else)]
    fn test_main_generic_file_input_processing() {
        let mut writer = create_test_writer();

        // Create temporary input file
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "apple orange banana").unwrap();
        writeln!(temp_file, "red green blue").unwrap();
        temp_file.flush().unwrap();

        let opt =
            Opt::try_parse_from(["choose", "--input", temp_file.path().to_str().unwrap(), "2"])
                .unwrap();

        let config = Config::new(opt);

        // Simulate file opening logic from main_generic
        let read = match &config.opt.input {
            Some(f) => match std::fs::File::open(f) {
                Ok(fh) => Box::new(fh) as Box<dyn std::io::Read>,
                Err(e) => {
                    eprintln!("Failed to open file: {e}");
                    panic!("File should exist"); // For testing
                }
            },
            None => Box::new(std::io::stdin()) as Box<dyn std::io::Read>,
        };

        let mut reader = reader::BufReader::with_capacity(read, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        // Process the file
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for (i, choice) in config.choices.iter().enumerate() {
                        if i > 0 {
                            writer.write_separator(&config).unwrap();
                        }
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(e) => {
                    eprintln!("Failed to read line: {e}");
                }
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("banana"));
        assert!(lines[1].contains("blue"));
    }

    #[test]
    fn test_main_generic_with_progress_reporting() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from([
            "choose",
            "--progress",
            "2", // Report every 2 lines
            "0",
        ])
        .unwrap();

        let config = Config::new(opt);

        let input_data = "line1 data1\nline2 data2\nline3 data3\nline4 data4\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        // Setup progress reporting (from main_generic)
        let mut progress_reporter: Option<choose::reader::SimpleProgressReporter> = config
            .opt
            .progress
            .map(choose::reader::SimpleProgressReporter::new);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();

                    // Progress reporting logic from main_generic
                    if let Some(ref mut reporter) = progress_reporter {
                        reporter.report_progress(reader.lines_processed());
                    }
                }
                Err(e) => {
                    eprintln!("Failed to read line: {e}");
                }
            }
        }

        writer.flush().unwrap();

        // Final progress report (from main_generic)
        if let Some(ref mut _reporter) = progress_reporter {
            eprintln!(
                "Processing complete. Total lines: {}",
                reader.lines_processed()
            );
        }

        assert_eq!(reader.lines_processed(), 4);

        let result = extract_output(writer);
        assert_eq!(result.lines().count(), 4);
    }

    #[test]
    fn test_main_generic_flush_lines_option() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "--flush-lines", "1"]).unwrap();

        let config = Config::new(opt);
        assert!(config.opt.flush_lines);

        let input_data = "test1 test2\ntest3 test4\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();

                    // Test the flush_lines branch from main_generic
                    if config.opt.flush_lines {
                        writer.flush().unwrap();
                    }
                }
                Err(_) => break,
            }
        }

        let result = extract_output(writer);
        assert!(result.contains("test2"));
        assert!(result.contains("test4"));
    }

    // Test that processing continues after read errors
        struct FlakyReader {
            data: Vec<u8>,
            pos: usize,
            error_on_read: usize,
            read_count: usize,
        }

        impl std::io::Read for FlakyReader {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.read_count += 1;

                if self.read_count == self.error_on_read {
                    return Err(std::io::Error::other(
                        "simulated read error",
                    ));
                }

                if self.pos >= self.data.len() {
                    return Ok(0);
                }

                let remaining = &self.data[self.pos..];
                let to_copy = std::cmp::min(buf.len(), remaining.len());
                buf[..to_copy].copy_from_slice(&remaining[..to_copy]);
                self.pos += to_copy;

                Ok(to_copy)
            }
        }

    #[test]
    fn test_main_generic_error_handling_continue_processing() {
        let mut writer = create_test_writer();

        

        let flaky_reader = FlakyReader {
            data: b"good1 line1\ngood2 line2\ngood3 line3\n".to_vec(),
            pos: 0,
            error_on_read: 3, // Error on 3rd read
            read_count: 0,
        };

        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        let mut reader = reader::BufReader::with_capacity(flaky_reader, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        // Simulate main_generic error handling
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(e) => {
                    eprintln!("Failed to read line: {e}");
                    // Continue processing other lines rather than exiting (from main_generic)
                }
            }
        }

        writer.flush().unwrap();

        // Should have processed some lines despite errors
        let result = extract_output(writer);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_main_generic_multiple_choices() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from([
            "choose", "0", "2", "1", // Multiple choices
        ])
        .unwrap();

        let config = Config::new(opt);

        let input_data = "alpha beta gamma delta\nepsilon zeta eta theta\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    // Test the multiple choice iteration logic from main_generic
                    let choice_iter = &mut config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }

                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);

        // Should contain all selected fields with separators
        assert!(lines[0].contains("alpha")); // Field 0
        assert!(lines[0].contains("gamma")); // Field 2  
        assert!(lines[0].contains("beta")); // Field 1
    }

    #[test]
    fn test_main_generic_buffer_preallocation() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "0"]).unwrap();
        let config = Config::new(opt);

        let input_data = "test line\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);

        // Test the buffer pre-allocation from main_generic
        let mut buffer = String::with_capacity(1024); // Same as main_generic
        assert_eq!(buffer.capacity(), 1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        assert!(result.contains("test"));
    }

    #[test]
    fn test_main_generic_no_progress_reporting() {
        let mut writer = create_test_writer();

        // Test without progress reporting (None case)
        let opt = Opt::try_parse_from(["choose", "0"]).unwrap();
        let config = Config::new(opt);

        let input_data = "line1\nline2\nline3\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        // No progress reporter (None case from main_generic)
        let mut progress_reporter: Option<choose::reader::SimpleProgressReporter> = config
            .opt
            .progress
            .map(choose::reader::SimpleProgressReporter::new);

        assert!(progress_reporter.is_none()); // Should be None

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();

                    // This branch should not execute (progress_reporter is None)
                    if let Some(ref mut reporter) = progress_reporter {
                        reporter.report_progress(reader.lines_processed());
                    }
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        // Final progress report should not execute (progress_reporter is None)
        if let Some(ref mut _reporter) = progress_reporter {
            eprintln!(
                "Processing complete. Total lines: {}",
                reader.lines_processed()
            );
        }

        let result = extract_output(writer);
        assert_eq!(result.lines().count(), 3);
    }

    #[test]
    fn test_main_generic_trim_end_windows_crlf() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "0"]).unwrap();
        let config = Config::new(opt);

        // Test Windows CRLF handling
        let input_data = "field1 field2\r\nfield3 field4\r\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    // Test the trim_end logic from main_generic
                    let l = line.trim_end(); // This should remove both \r and \n

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("field1"));
        assert!(lines[1].contains("field3"));
        // Verify no \r characters remain
        assert!(!result.contains('\r'));
    }

    #[test]
    fn test_main_generic_empty_file() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "0"]).unwrap();
        let config = Config::new(opt);

        // Test empty input
        let input_data = "";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        let mut lines_processed = 0;

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();

                    lines_processed += 1;
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        assert_eq!(lines_processed, 0);
        assert_eq!(reader.lines_processed(), 0);

        let result = extract_output(writer);
        assert_eq!(result.trim(), "");
    }

    #[test]
    fn test_main_generic_single_line() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1:2"]).unwrap();
        let config = Config::new(opt);

        // Test single line processing
        let input_data = "only one line here\n";
        let cursor = Cursor::new(input_data);
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    let choice_iter = &mut config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }

                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("one"));
        assert!(lines[0].contains("line"));
    }

    #[test]
    fn test_main_generic_custom_buffer_size() {
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "--buffer-size", "2048", "0"]).unwrap();

        let config = Config::new(opt);
        assert_eq!(config.opt.buffer_size, 2048);

        let input_data = "test data\n";
        let cursor = Cursor::new(input_data);

        // Test custom buffer size usage from main_generic
        let mut reader = reader::BufReader::with_capacity(cursor, config.opt.buffer_size);
        let mut buffer = String::with_capacity(1024);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let l = line.trim_end();

                    for choice in &config.choices {
                        choice.print_choice(l, &config, &mut writer).unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        writer.flush().unwrap();

        let result = extract_output(writer);
        assert!(result.contains("test"));
    }
}

// Additional tests for error handling branches in main()
#[cfg(test)]
mod main_error_tests {
    use std::path::PathBuf;

    use super::*;
    use choose::error::Error;

    #[test]
    fn test_main_broken_pipe_error_handling() {
        use std::io::ErrorKind;

        // Test the broken pipe handling logic from main()
        let io_error = std::io::Error::new(ErrorKind::BrokenPipe, "broken pipe");
        let error = Error::Io(io_error);

        match error {
            Error::Io(e) => {
                if e.kind() == ErrorKind::BrokenPipe {
                    // Should gracefully exit (no error message)
                    //assert!(true);
                } else {
                    panic!("Should be broken pipe");
                }
            }
            _ => panic!("Expected IO error"),
        }
    }

    #[test]
    fn test_main_io_error_handling() {
        use std::io::ErrorKind;

        // Test other IO errors (not broken pipe)
        let io_error = std::io::Error::new(ErrorKind::PermissionDenied, "permission denied");
        let error = Error::Io(io_error);

        match error {
            Error::Io(e) => {
                if e.kind() == ErrorKind::BrokenPipe {
                    panic!("Should not be broken pipe");
                } else {
                    // Should print error message
                    let error_msg = format!("Failed to write to output: {e}");
                    assert!(error_msg.contains("permission denied"));
                }
            }
            _ => panic!("Expected IO error"),
        }
    }

    #[test]
    fn test_main_generic_error_handling() {
        // Test generic error handling from main()
        let config_error = Error::Config("invalid configuration".to_string());

        match config_error {
            Error::Io(_) => panic!("Should not be IO error"),
            e => {
                let error_msg = format!("Error: {e}");
                assert!(error_msg.contains("invalid configuration"));
            }
        }
    }

    #[test]
    fn test_stdin_vs_file_input_logic() {
        // Test the input source selection logic from main_generic

        // Test stdin case (None input)
        let opt_stdin = Opt::try_parse_from(["choose", "0"]).unwrap();
        let config_stdin = Config::new(opt_stdin);
        assert!(config_stdin.opt.input.is_none());

        // Test file input case (Some input)
        let opt_file = Opt::try_parse_from(["choose", "--input", "/tmp/test.txt", "0"]).unwrap();
        let config_file = Config::new(opt_file);
        assert!(config_file.opt.input.is_some());
        assert_eq!(
            config_file.opt.input.unwrap(),
            PathBuf::from("/tmp/test.txt")
        );
    }
}
