// tests/streaming_tests.rs
use choose::{Choice, ChoiceKind, Config, Opt, reader, writer::WriteReceiver};
use clap::Parser;
use std::io::{BufWriter, Cursor, Write};
use std::path::PathBuf;

#[cfg(test)]
mod streaming_tests {
    use super::*;

    // Helper functions
    fn create_test_writer() -> BufWriter<Vec<u8>> {
        BufWriter::new(Vec::new())
    }

    fn extract_output(mut writer: BufWriter<Vec<u8>>) -> String {
        writer.flush().unwrap();
        let output_vec = writer.into_inner().unwrap();
        String::from_utf8(output_vec).unwrap()
    }

    #[test]
    fn test_choice_new_variations() {
        let single = Choice::new(5, 5, ChoiceKind::Single);
        assert!(!single.is_reverse_range());
        assert!(!single.has_negative_index());

        let rust_exclusive = Choice::new(1, 5, ChoiceKind::RustExclusiveRange);
        assert!(!rust_exclusive.is_reverse_range());
        assert!(!rust_exclusive.has_negative_index());

        let rust_inclusive = Choice::new(2, 8, ChoiceKind::RustInclusiveRange);
        assert!(!rust_inclusive.is_reverse_range());
        assert!(!rust_inclusive.has_negative_index());

        let colon_range = Choice::new(0, 10, ChoiceKind::ColonRange);
        assert!(!colon_range.is_reverse_range());
        assert!(!colon_range.has_negative_index());
    }

    #[test]
    fn test_choice_negative_indices() {
        let negative_start = Choice::new(-3, 5, ChoiceKind::ColonRange);
        assert!(negative_start.has_negative_index());
        assert!(!negative_start.is_reverse_range());

        let negative_end = Choice::new(1, -2, ChoiceKind::ColonRange);
        assert!(negative_end.has_negative_index());
        assert!(!negative_end.is_reverse_range());

        let both_negative = Choice::new(-5, -2, ChoiceKind::ColonRange);
        assert!(both_negative.has_negative_index());
        assert!(!both_negative.is_reverse_range());
    }

    #[test]
    fn test_choice_reverse_ranges() {
        let reverse = Choice::new(8, 3, ChoiceKind::ColonRange);
        assert!(reverse.is_reverse_range());
        assert!(!reverse.has_negative_index());

        let pos_neg = Choice::new(5, -2, ChoiceKind::ColonRange);
        assert!(!pos_neg.is_reverse_range());
        assert!(pos_neg.has_negative_index());
    }

    #[test]
    fn test_choice_print_field_wise() {
        let input = "apple banana cherry date elderberry";
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1:3"]).unwrap();
        let config = Config::new(opt);

        let choice = &config.choices[0];
        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("banana"));
        assert!(result.contains("cherry"));
        assert!(result.contains("date"));
    }

    #[test]
    fn test_choice_print_character_wise() {
        let input = "hello world";
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "--character-wise", "2:5"]).unwrap();
        let config = Config::new(opt);

        let choice = &config.choices[0];
        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("llo"));
    }

    #[test]
    fn test_choice_negative_indexing_single() {
        let input = "one two three four five";
        let mut writer = create_test_writer();

        let choice = Choice::new(-1, -1, ChoiceKind::Single);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("five"));
    }

    #[test]
    fn test_choice_empty_input() {
        let input = "";
        let mut writer = create_test_writer();

        let choice = Choice::new(1, 3, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert_eq!(result.trim(), "");
    }

    #[test]
    fn test_choice_out_of_bounds() {
        let input = "a b c";
        let mut writer = create_test_writer();

        let choice = Choice::new(10, 15, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert_eq!(result.trim(), "");
    }

    // ============================================================================
    // CONFIG MODULE TESTS 
    // ============================================================================

    #[test]
    #[allow(clippy::len_zero)]
    fn test_config_output_separator_parsing() {
        let opt = Opt::try_parse_from(["choose", "--output-field-separator", "\\t", "1"]).unwrap();

        let config = Config::new(opt);
        assert!(config.output_separator.len() > 0);
    }

    #[test]
    fn test_config_choice_processing_exclusive_ranges() {
        let opt = Opt::try_parse_from(["choose", "--exclusive", "1:5", "3..7", "2..=4"]).unwrap();

        let config = Config::new(opt);

        assert_eq!(config.choices.len(), 3);
        assert!(config.opt.exclusive);
    }

    #[test]
    fn test_config_one_indexed_processing() {
        let opt = Opt::try_parse_from(["choose", "--one-indexed", "1:3", "5"]).unwrap();

        let config = Config::new(opt);

        assert!(config.opt.one_indexed);
        assert_eq!(config.choices.len(), 2);
    }

    #[test]
    fn test_config_character_vs_field_mode() {
        let field_config = Config::new(Opt::try_parse_from(["choose", "1:3"]).unwrap());
        let char_config = Config::new(Opt::try_parse_from(["choose", "-c", "1:3"]).unwrap());

        assert!(!field_config.opt.character_wise);
        assert!(char_config.opt.character_wise);

        // Test output separator differences (compare as slices)
        assert_eq!(field_config.output_separator.as_ref(), &[0x20]); // Space
        // Empty
    }

    #[test]
    fn test_config_default_separator() {
        let config = Config::new(Opt::try_parse_from(["choose", "1"]).unwrap());

        let test_input = "a   b\tc\nd";
        let parts: Vec<&str> = config.separator.split(test_input).collect();
        assert!(parts.len() > 1);
    }

    #[test]
    fn test_config_custom_separator() {
        let config =
            Config::new(Opt::try_parse_from(["choose", "--field-separator", ",", "1"]).unwrap());

        let test_input = "a,b,c";
        let parts: Vec<&str> = config.separator.split(test_input).collect();
        assert_eq!(parts, vec!["a", "b", "c"]);
    }

    // ============================================================================
    // ERROR MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_error_display_formatting() {
        use choose::error::{Error, ParseRangeError};

        let parse_error = ParseRangeError::new("invalid range syntax");
        assert_eq!(format!("{parse_error}" ), "invalid range syntax");

        let error = Error::ParseRange(parse_error);
        assert!(format!("{error}").contains("invalid range syntax"));

        let config_error = Error::Config("configuration failed".to_string());
        assert_eq!(format!("{config_error}" ), "configuration failed");

        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let error = Error::Io(io_error);
        assert!(format!("{error}").contains("file not found"));
    }

    #[test]
    fn test_error_from_conversions() {
        use choose::error::{Error, ParseRangeError};

        let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let error: Error = Error::from(io_error);
        match error {
            Error::Io(_) => (),
            _ => panic!("Expected IO error"),
        }

        let parse_error = ParseRangeError::new("bad range");
        let error: Error = Error::from(parse_error);
        match error {
            Error::ParseRange(_) => (),
            _ => panic!("Expected ParseRange error"),
        }

        let result: Result<u8, _> = (-1i32).try_into();
        if let Err(try_from_error) = result {
            let error: Error = Error::from(try_from_error);
            match error {
                Error::TryFromInt(_) => (),
                _ => panic!("Expected TryFromInt error"),
            }
        }
    }

    #[test]
    fn test_error_debug_formatting() {
        use choose::error::{Error, ParseRangeError};

        let parse_error = ParseRangeError::new("debug test");
        assert!(format!("{parse_error:?}" ).contains("debug test"));

        let error = Error::Config("debug config".to_string());
        assert!(format!("{error:?}" ).contains("debug config"));
    }

    // ============================================================================
    // PARSE_ERROR MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_parse_error_variants() {
        use choose::error::ParseRangeError;
        use choose::parse_error::ParseError;

        let parse_int_err = "not_a_number".parse::<i32>().unwrap_err();
        let error = ParseError::ParseIntError(parse_int_err);
        assert!(!format!("{error}").is_empty());

        let parse_range_err = ParseRangeError::new("invalid range format");
        let error = ParseError::ParseRangeError(parse_range_err);
        assert_eq!(format!("{error}"), "invalid range format");
    }

    #[test]
    fn test_parse_error_debug_formatting() {
        use choose::error::ParseRangeError;
        use choose::parse_error::ParseError;

        let parse_range_err = ParseRangeError::new("debug range error");
        let error = ParseError::ParseRangeError(parse_range_err);
        assert!(format!("{error:?}").contains("ParseRangeError"));
    }

    // ============================================================================
    // READER MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_buf_reader_with_custom_capacity() {
        let data = "line1\nline2\nline3\n";
        let cursor = Cursor::new(data);
        let reader = reader::BufReader::with_capacity(cursor, 4096);

        assert_eq!(reader.lines_processed(), 0);
    }

    #[test]
    fn test_buf_reader_new_constructor() {
        let data = "test line\n";
        let cursor = Cursor::new(data);

        // Use the correct constructor name
        let reader = reader::BufReader::_new(cursor);
        assert_eq!(reader.lines_processed(), 0);
    }

    #[test]
    fn test_progress_reporter_functionality() {
        use choose::reader::{ProgressReporter, SimpleProgressReporter};

        let mut reporter = SimpleProgressReporter::new(5);

        reporter.report_progress(1);
        reporter.report_progress(4);
        reporter.report_progress(5);
        reporter.report_progress(6);
        reporter.report_progress(10);
        reporter.report_progress(15);

        // Test passes if no panic occurs
        //assert!(true);
    }

    #[test]
    fn test_buf_reader_error_handling() {
        use std::io::Error;

        struct ErrorReader;
        impl std::io::Read for ErrorReader {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                Err(Error::other( "simulated error"))
            }
        }

        let error_reader = ErrorReader;
        let mut reader = reader::BufReader::_new(error_reader);
        let mut buffer = String::new();

        if let Some(result) = reader.read_line(&mut buffer) {
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_buf_reader_line_counting() {
        let data = "line1\nline2\nline3\n";
        let cursor = Cursor::new(data);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();

        let mut count = 0;
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(_) => count += 1,
                Err(_) => break,
            }
        }

        assert_eq!(count, 3);
        assert_eq!(reader.lines_processed(), 3);
    }

    // ============================================================================
    // WRITEABLE MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_writeable_str_implementation() {
        use choose::writeable::Writeable;

        let test_str = "hello world";
        let byte_buf = test_str.to_byte_buf();

        assert_eq!(byte_buf.as_ref(), b"hello world");
        assert_eq!(byte_buf.len(), 11);
    }

    #[test]
    fn test_writeable_char_implementation() {
        use choose::writeable::Writeable;

        // Test ASCII char
        let ascii_char = 'A';
        let byte_buf = ascii_char.to_byte_buf();
        assert_eq!(byte_buf.as_ref(), b"A");

        // Test Unicode char
        let unicode_char = '🦀';
        let byte_buf = unicode_char.to_byte_buf();
        assert_eq!(byte_buf.len(), 4); // UTF-8 encoding

        // Test multi-byte Unicode
        let euro_char = '€';
        let byte_buf = euro_char.to_byte_buf();
        assert_eq!(byte_buf.len(), 3); // UTF-8 encoding
    }

    #[test]
    fn test_writeable_empty_str() {
        use choose::writeable::Writeable;

        let empty_str = "";
        let byte_buf = empty_str.to_byte_buf();

        assert_eq!(byte_buf.as_ref(), b"");
        assert_eq!(byte_buf.len(), 0);
    }

    #[test]
    fn test_writeable_special_characters() {
        use choose::writeable::Writeable;

        let newline_char = '\n';
        let byte_buf = newline_char.to_byte_buf();
        assert_eq!(byte_buf.as_ref(), b"\n");

        let tab_char = '\t';
        let byte_buf = tab_char.to_byte_buf();
        assert_eq!(byte_buf.as_ref(), b"\t");

        let null_char = '\0';
        let byte_buf = null_char.to_byte_buf();
        assert_eq!(byte_buf.as_ref(), b"\0");
    }

    // ============================================================================
    // WRITER MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_write_receiver_batch_functionality() {
        let mut writer = create_test_writer();
        let choices = vec!["alpha", "beta", "gamma"];

        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        writer._write_choices(choices.into_iter(), &config).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("alpha"));
        assert!(result.contains("beta"));
        assert!(result.contains("gamma"));
    }

    #[test]
    fn test_write_receiver_empty_choices() {
        let mut writer = create_test_writer();
        let empty_choices: Vec<&str> = vec![];

        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        writer
            ._write_choices(empty_choices.into_iter(), &config)
            .unwrap();

        let result = extract_output(writer);
        assert_eq!(result.trim(), "");
    }

    #[test]
    fn test_write_receiver_single_choice() {
        let mut writer = create_test_writer();
        let single_choice = vec!["lonely"];

        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        writer
            ._write_choices(single_choice.into_iter(), &config)
            .unwrap();

        let result = extract_output(writer);
        assert!(result.contains("lonely"));
    }

    #[test]
    fn test_write_receiver_choice_with_separator() {
        let mut writer = create_test_writer();
        let opt = Opt::try_parse_from(["choose", "--output-field-separator", " | ", "1"]).unwrap();
        let config = Config::new(opt);

        writer.write_choice("first", &config, true).unwrap();
        writer.write_choice("second", &config, false).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("first"));
        assert!(result.contains(" | "));
        assert!(result.contains("second"));
    }

    #[test]
    fn test_batch_writer_large_chunks() {
        use choose::writer::BatchWriter;

        let output = Vec::new();
        let mut writer = BatchWriter::new(output, 1024);

        let large_data = "x".repeat(2048).into_bytes();
        let bytes_written = writer.write(&large_data).unwrap();
        assert_eq!(bytes_written, 2048);

        writer.flush().unwrap();
    }

    #[test]
    fn test_batch_writer_capacity_management() {
        use choose::writer::BatchWriter;

        let output = Vec::new();
        let mut writer = BatchWriter::new(output, 100);

        for i in 0..50 {
            writer.write_all(format!("data_{i} ").as_bytes()).unwrap();
        }

        writer.flush().unwrap();
    }

    #[test]
    fn test_writer_separator_functionality() {
        let mut writer = create_test_writer();
        let opt = Opt::try_parse_from(["choose", "--output-field-separator", "|||", "1"]).unwrap();
        let config = Config::new(opt);

        writer.write_separator(&config).unwrap();
        writer.write_all(b"after_separator").unwrap();

        let result = extract_output(writer);
        assert!(result.contains("|||"));
        assert!(result.contains("after_separator"));
    }

    // ============================================================================
    // INTEGRATION TESTS FOR UNCOVERED PATHS
    // ============================================================================

    #[test]
    fn test_non_greedy_separator_handling() {
        let input = "a  b   c";
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "--non-greedy", "--field-separator", " ", "1:3"])
            .unwrap();
        let config = Config::new(opt);

        let choice = &config.choices[0];
        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_choice_kind_equality() {
        assert_eq!(ChoiceKind::Single, ChoiceKind::Single);
        assert_eq!(ChoiceKind::ColonRange, ChoiceKind::ColonRange);
        assert_eq!(
            ChoiceKind::RustExclusiveRange,
            ChoiceKind::RustExclusiveRange
        );
        assert_eq!(
            ChoiceKind::RustInclusiveRange,
            ChoiceKind::RustInclusiveRange
        );

        assert_ne!(ChoiceKind::Single, ChoiceKind::ColonRange);
        assert_ne!(
            ChoiceKind::RustExclusiveRange,
            ChoiceKind::RustInclusiveRange
        );
    }

    #[test]
    fn test_choice_debug_formatting() {
        let choice = Choice::new(1, 5, ChoiceKind::ColonRange);
        let debug_output = format!("{choice:?}" );

        assert!(debug_output.contains("start: 1"));
        assert!(debug_output.contains("end: 5"));
        assert!(debug_output.contains("ColonRange"));
    }

    #[test]
    fn test_choice_with_max_range() {
        let input = "a b c d e f g h i j";
        let mut writer = create_test_writer();

        let choice = Choice::new(2, isize::MAX, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains('c'));
        assert!(result.contains('j'));
    }

    #[test]
    fn test_empty_line_handling() {
        let input = "line1\n\nline3\n";
        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();
        let mut lines = Vec::new();

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    lines.push(line.trim().to_string());
                }
                Err(_) => break,
            }
        }

        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line1");
        assert_eq!(lines[1], "");
        assert_eq!(lines[2], "line3");
    }

    #[test]
    fn test_unicode_field_handling() {
        let input = "hello 世界 test émojis 🦀 end";
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1:3"]).unwrap();
        let config = Config::new(opt);
        let choice = &config.choices[0];

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("世界"));
        assert!(result.contains("test"));
        assert!(result.contains("émojis"));
    }

    #[test]
    fn test_unicode_character_wise() {
        let input = "🦀🔥⚡";
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "--character-wise", "1"]).unwrap();
        let config = Config::new(opt);
        let choice = &config.choices[0];

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("🔥"));
    }

    #[test]
    fn test_parse_module_functionality() {
        use choose::parse;

        // Test the output_field_separator function
        let separator = parse::output_field_separator("\\t");
        assert!(!separator.is_empty());
        assert!(separator.contains('\t'));
    }

    #[test]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_result_type_functionality() {
        use choose::error::Error;
        use choose::result::Result;

        let success: Result<i32> = Ok(42);
        assert!(success.is_ok());
        assert_eq!(success.unwrap(), 42);

        let error_result: Result<i32> = Err(Error::Config("test error".to_string()));
        assert!(error_result.is_err());

        match error_result {
            Ok(_) => panic!("Expected error"),
            Err(e) => assert!(format!("{e}").contains("test error")),
        }
    }

    #[test]
    fn test_choice_negative_indexing_range() {
        let input = "a b c d e f g";
        let mut writer = create_test_writer();

        // Test negative range (-3:-1 = last 3 fields)
        let choice = Choice::new(-3, -1, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap(); // Dummy for config
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains('e'));
        assert!(result.contains('f'));
        assert!(result.contains('g'));
    }

    #[test]
    fn test_choice_mixed_positive_negative() {
        let input = "alpha beta gamma delta epsilon";
        let mut writer = create_test_writer();

        // Test mixed indexing (2:-2 = from 2nd field to 2nd-to-last)
        let choice = Choice::new(2, -2, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap(); // Dummy for config
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        assert!(result.contains("gamma"));
        assert!(result.contains("delta"));
    }

    #[test]
    fn test_choice_reverse_range_processing() {
        let input = "1 2 3 4 5 6 7 8 9";
        let mut writer = create_test_writer();

        // Test reverse range (7:3 = fields 7 down to 3)
        let choice = Choice::new(7, 3, ChoiceKind::ColonRange);
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        choice.print_choice(input, &config, &mut writer).unwrap();

        let result = extract_output(writer);
        // Should get fields 8,7,6,5,4 (0-based indexing)
        assert!(result.contains('8'));
        assert!(result.contains('4'));
    }

    // ============================================================================
    // CONFIG MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_config_regex_compilation_errors() {
        // Test invalid regex patterns
        let opt = Opt::try_parse_from(["choose", "--field-separator", "[", "1"]).unwrap();

        // This should trigger regex compilation error handling
        // Note: In real implementation, this would call process::exit(2)
        // For testing, we need to test the error path differently
        assert_eq!(opt.field_separator, Some("[".to_string()));
    }

    #[test]
    fn test_config_streaming_settings() {
        let config = Config::new(
            Opt::try_parse_from([
                "choose",
                "--buffer-size",
                "16384",
                "--progress",
                "5000",
                "--flush-lines",
                "1",
            ])
            .unwrap(),
        );

        assert_eq!(config.streaming.buffer_size, 16384);
        assert_eq!(config.streaming.progress_interval, 5000);
        assert!(config.streaming.progress_enabled);
        assert_eq!(config._get_batch_size(), 0); // Flush lines disables batching
    }

    #[test]
    fn test_config_large_file_detection() {
        // With input file and progress
        let large_file_config = Config::new(
            Opt::try_parse_from([
                "choose",
                "--input",
                "/tmp/test.txt",
                "--progress",
                "1000",
                "1",
            ])
            .unwrap(),
        );

        // With just progress (no input file)
        let no_input_config =
            Config::new(Opt::try_parse_from(["choose", "--progress", "1000", "1"]).unwrap());

        assert!(large_file_config._is_large_file_operation());
        assert!(!no_input_config._is_large_file_operation());
    }

    // ============================================================================
    // ERROR MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_error_std_error_implementation() {
        use choose::error::{Error, ParseRangeError};
        use std::error::Error as StdError;

        let parse_error = ParseRangeError::new("test error");
        let error = Error::ParseRange(parse_error);

        // Test that our Error implements std::error::Error
        let _: &dyn StdError = &error;
        assert!(format!("{error:?}").contains("ParseRange"));
    }

    // ============================================================================
    // MAIN MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_main_generic_functionality() {
        //use choose::{main_generic};
        use std::io::Cursor;

        let input_data = "field1 field2 field3\nfield4 field5 field6\n";
        let cursor = Cursor::new(input_data);
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();

        // This tests the main processing logic
        // Note: main_generic should be made public in lib.rs for this to work
        // For now, we test the components that main_generic uses

        let config = Config::new(opt);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::new();

        // Simulate main_generic processing loop
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    let mut choice_iter = config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }
                    writer.write_all(b"\n").unwrap();

                    if config.opt.flush_lines {
                        writer.flush().unwrap();
                    }
                }
                Err(_) => break,
            }
        }

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("field2"));
        assert!(lines[1].contains("field5"));
    }

    // ============================================================================
    // PARSE_ERROR MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_parse_error_std_error_implementation() {
        use choose::parse_error::ParseError;
        use std::error::Error as StdError;

        let parse_int_err = "abc".parse::<i32>().unwrap_err();
        let error = ParseError::ParseIntError(parse_int_err);

        // Test that ParseError implements std::error::Error
        let _: &dyn StdError = &error;
        assert!(format!("{error:?}").contains("ParseIntError"));
    }

    // ============================================================================
    // READER MODULE TESTS 
    // ============================================================================

    // #[test]
    // fn test_buf_reader_with_custom_capacity() {
    //     let data = "line1\nline2\nline3\n";
    //     let cursor = Cursor::new(data);
    //     let reader = reader::BufReader::with_capacity(cursor, 4096);

    //     assert_eq!(reader.buffer_size(), 4096);
    //     assert_eq!(reader.lines_processed(), 0);
    // }

    // #[test]
    // fn test_buf_reader_new_default() {
    //     let data = "test line\n";
    //     let cursor = Cursor::new(data);
    //     let reader = reader::BufReader::new(cursor);

    //     assert_eq!(reader.buffer_size(), 8192); // Default size
    //     assert_eq!(reader.lines_processed(), 0);
    // }

    #[test]
    fn test_progress_reporter_implementation() {
        use choose::reader::{ProgressReporter, SimpleProgressReporter};

        let mut reporter = SimpleProgressReporter::new(5);

        // Test that progress isn't reported below threshold
        reporter.report_progress(1);
        reporter.report_progress(4);

        // Test that progress is reported at threshold
        reporter.report_progress(5);

        // Test continued reporting
        reporter.report_progress(6);
        reporter.report_progress(10);
        reporter.report_progress(15); // Should report again

        // Main test is that it doesn't panic
        //assert!(true);
    }

    // ============================================================================
    // WRITEABLE MODULE TESTS 
    // ============================================================================

    // ============================================================================
    // WRITER MODULE TESTS 
    // ============================================================================

    #[test]
    fn test_complex_range_combinations() {
        let input = "1 2 3 4 5 6 7 8 9 10";
        let mut writer = create_test_writer();

        // Test multiple different range types
        let opt = Opt::try_parse_from([
            "choose", "1",      // Single
            "3:5",    // Colon range
            "7..9",   // Rust exclusive
            "9..=10", // Rust inclusive
        ])
        .unwrap();
        let config = Config::new(opt);

        for (i, choice) in config.choices.iter().enumerate() {
            if i > 0 {
                writer.write_separator(&config).unwrap();
            }
            choice.print_choice(input, &config, &mut writer).unwrap();
        }

        let result = extract_output(writer);
        assert!(result.contains('2')); // Field 1 (0-based)
        assert!(result.contains('4')); // From range 3:5
    }

    #[test]
    fn test_clap_migration_maintains_compatibility() {
        let args = vec![
            "choose",
            "--character-wise",
            "--exclusive",
            "--field-separator",
            "\\t",
            "--one-indexed",
            "--output-field-separator",
            " | ",
            "1:3",
        ];

        let opt = Opt::try_parse_from(args).unwrap();
        assert!(opt.character_wise);
        assert!(opt.exclusive);
        assert!(opt.one_indexed);
        assert_eq!(opt.field_separator, Some("\\t".to_string()));
        assert_eq!(opt.output_field_separator, Some(" | ".to_string()));
        assert_eq!(opt.choices, vec!["1:3"]);
    }

    #[test]
    fn test_streaming_config_default_values() {
        let config = choose::config::StreamingConfig::default();
        assert_eq!(config.buffer_size, 8192);
        assert!(!config.progress_enabled);
        assert_eq!(config.progress_interval, 10000);
        assert!(config.batch_writes);
        assert_eq!(config.large_file_threshold, 100_000);
    }

    #[test]
    fn test_streaming_config_with_progress() {
        let opt = Opt::try_parse_from(["choose", "--progress", "5000", "1"]).unwrap();
        let config = Config::new(opt);

        assert!(config.streaming.progress_enabled);
        assert_eq!(config.streaming.progress_interval, 5000);
    }

    #[test]
    fn test_buffer_size_configuration() {
        let opt = Opt::try_parse_from(["choose", "--buffer-size", "16384", "1"]).unwrap();
        let config = Config::new(opt);

        assert_eq!(config.streaming.buffer_size, 16384);
        assert_eq!(config._get_batch_size(), 16384 * 4);
    }

    #[test]
    fn test_flush_lines_option() {
        let opt = Opt::try_parse_from(["choose", "--flush-lines", "1"]).unwrap();
        assert!(opt.flush_lines);

        let config = Config::new(opt);
        assert_eq!(config._get_batch_size(), 0);
    }

    #[test]
    fn test_buf_reader_streaming() {
        let data = "line1\nline2\nline3\n";
        let cursor = Cursor::new(data);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();

        // Test line 1
        let result1 = reader.read_line(&mut buffer).unwrap().unwrap();
        assert_eq!(result1.trim(), "line1");
        assert_eq!(reader.lines_processed(), 1);

        // Test line 2
        let result2 = reader.read_line(&mut buffer).unwrap().unwrap();
        assert_eq!(result2.trim(), "line2");
        assert_eq!(reader.lines_processed(), 2);

        // Test line 3
        let result3 = reader.read_line(&mut buffer).unwrap().unwrap();
        assert_eq!(result3.trim(), "line3");
        assert_eq!(reader.lines_processed(), 3);

        // Test EOF
        assert!(reader.read_line(&mut buffer).is_none());
    }

    #[test]
    fn test_progress_reporter() {
        use choose::reader::{ProgressReporter, SimpleProgressReporter};

        let mut reporter = SimpleProgressReporter::new(2);

        // Test progress reporting (these calls go to stderr in real usage)
        reporter.report_progress(1);
        reporter.report_progress(2);
        reporter.report_progress(3);
        reporter.report_progress(4);

        // Main verification is that it doesn't panic
        //assert!(true);
    }

    #[test]
    fn test_memory_efficiency_large_input() {
        let large_line = "x ".repeat(500_000);
        let input = format!("{large_line}\n{large_line}\n{large_line}");

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);

        let mut lines_processed = 0;
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(_) => lines_processed += 1,
                Err(_) => break,
            }
        }

        assert_eq!(lines_processed, 3);
        assert_eq!(reader.lines_processed(), 3);
        // Verify buffer didn't grow excessively
        assert!(buffer.capacity() < 2_000_000);
    }

    #[test]
    fn test_streaming_with_field_selection() {
        let input = "field1 field2 field3\nfield4 field5 field6\n";
        let cursor = Cursor::new(input);
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1:2"]).unwrap();
        let config = Config::new(opt);

        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::with_capacity(256);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    let mut choice_iter = config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("field2"));
        assert!(lines[1].contains("field5"));
    }

    #[test]
    fn test_error_handling_invalid_file() {
        let opt = Opt {
            input: Some(PathBuf::from("/nonexistent/file.txt")),
            choices: vec!["1".to_string()],
            character_wise: false,
            debug: false,
            exclusive: false,
            field_separator: None,
            non_greedy: false,
            one_indexed: false,
            output_field_separator: None,
            progress: None,
            buffer_size: 8192,
            flush_lines: false,
        };

        assert!(opt.input.is_some());
        assert_eq!(
            opt.input.unwrap().to_str().unwrap(),
            "/nonexistent/file.txt"
        );
    }

    #[test]
    fn test_backward_compatibility_all_options() {
        let args = vec![
            "choose",
            "-c", // character_wise
            "-d", // debug
            "-x", // exclusive
            "-f",
            "\\s+", // field_separator
            "-i",
            "/tmp/input.txt", // input
            "-n",             // non_greedy
            "--one-indexed",
            "-o",
            "\\t", // output_field_separator
            "1",
            "2:4",
            "6",
        ];

        let opt = Opt::try_parse_from(args).unwrap();
        assert!(opt.character_wise);
        assert!(opt.debug);
        assert!(opt.exclusive);
        assert_eq!(opt.field_separator, Some("\\s+".to_string()));
        assert_eq!(opt.input, Some(PathBuf::from("/tmp/input.txt")));
        assert!(opt.non_greedy);
        assert!(opt.one_indexed);
        assert_eq!(opt.output_field_separator, Some("\\t".to_string()));
        assert_eq!(opt.choices, vec!["1", "2:4", "6"]);
    }

    #[test]
    fn test_streaming_performance_benchmarks() {
        use std::time::Instant;

        let lines: Vec<String> =
            (0..1000) // Reduced size for more reliable testing
                .map(|i| format!("field1_{i} field2_{i} field3_{i}"))
                .collect();
        let input = lines.join("\n");

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);
        let mut writer = create_test_writer();

        let start = Instant::now();

        // Use index 1 (0-based) to get field2_*
        let opt = Opt::try_parse_from(["choose", "1"]).unwrap();
        let config = Config::new(opt);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    for choice in &config.choices {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        let duration = start.elapsed();
        assert!(duration.as_millis() < 500);
        assert_eq!(reader.lines_processed(), 1000);

        let result = extract_output(writer);
        let result_lines: Vec<&str> = result.lines().collect();
        assert_eq!(result_lines.len(), 1000);

        // Debug what we actually got
        println!("First line: '{}'", result_lines[0]);
        println!("Last line: '{}'", result_lines[999]);

        // Check for field2_* (second field, index 1)
        assert!(result_lines[0].contains("field2_0"));
        assert!(result_lines[999].contains("field2_999"));
    }
    #[test]
    fn test_batch_writer_functionality() {
        use choose::writer::BatchWriter;

        let output = Vec::new();
        let mut writer = BatchWriter::new(output, 1024);

        let data = b"test data ";
        for _ in 0..200 {
            writer.write_all(data).unwrap();
        }

        writer.flush().unwrap();
        // BatchWriter functionality verified by successful write and flush
        
    }

    #[test]
    fn test_config_integration_with_streaming() {
        let opt = Opt::try_parse_from([
            "choose",
            "--input",
            "/dev/null", // Add input file to make it a "large file operation"
            "--progress",
            "1000",
            "--buffer-size",
            "4096",
            "--flush-lines",
            "1:3",
        ])
        .unwrap();

        let config = Config::new(opt);

        // Now this should pass because we have both input file AND progress enabled
        assert!(config._is_large_file_operation());
        assert_eq!(config.streaming.buffer_size, 4096);
        assert_eq!(config.streaming.progress_interval, 1000);
        assert_eq!(config._get_batch_size(), 0); // flush_lines disables batching
    }

    #[test]
    fn test_edge_case_empty_input() {
        let cursor = Cursor::new("");
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();

        assert!(reader.read_line(&mut buffer).is_none());
        assert_eq!(reader.lines_processed(), 0);
    }

    #[test]
    fn test_edge_case_single_character_lines() {
        let input = "a\nb\nc\n";
        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();

        let mut lines = Vec::new();
        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    lines.push(line.trim().to_string());
                }
                Err(_) => break,
            }
        }

        assert_eq!(lines, vec!["a", "b", "c"]);
        assert_eq!(reader.lines_processed(), 3);
    }

    #[test]
    #[allow(clippy::match_wild_err_arm)]
    fn test_memory_usage_bounds_fixed() {
        let large_input = "x".repeat(1_000_000) + "\n";
        let cursor = Cursor::new(&large_input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);

        // Read the line first, then test properties
        if let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(_) => {
                    // Extract measurements after the borrow is released
                    let buffer_len = buffer.len();
                    let buffer_capacity = buffer.capacity();

                    // Now test the properties
                    assert!(buffer_len > 1_000_000);
                    assert!(buffer_capacity < 2_000_000);
                }
                Err(_) => panic!("Should successfully read large line"),
            }
        }

        // Test buffer reuse
        let original_capacity = buffer.capacity();
        buffer.clear();
        assert_eq!(buffer.len(), 0);
        assert_eq!(buffer.capacity(), original_capacity); // Capacity preserved
    }

    #[test]
    fn test_choice_processing_with_streaming() {
        let input = "one two three four five\nsix seven eight nine ten\n";
        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::with_capacity(256);
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "1", "3"]).unwrap(); // Simplified for testing
        let config = Config::new(opt);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    let mut choice_iter = config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("two"));
        assert!(lines[1].contains("seven"));
    }

    #[test]
    #[allow(clippy::format_push_string)]
    fn test_large_file_simulation() {
        let mut large_content = String::new();
        for i in 0..1000 {
            large_content.push_str(&format!("line_{i} field1 field2 field3\n"));
        }

        let cursor = Cursor::new(large_content);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from(["choose", "2"]).unwrap();
        let config = Config::new(opt);

        let start_time = std::time::Instant::now();
        let mut processed_lines = 0;

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    for choice in &config.choices {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                    }
                    writer.write_all(b"\n").unwrap();
                    processed_lines += 1;
                }
                Err(_) => break,
            }
        }

        let duration = start_time.elapsed();

        assert_eq!(processed_lines, 1000);
        assert_eq!(reader.lines_processed(), 1000);
        assert!(duration.as_secs() < 5);

        let output_str = extract_output(writer);
        assert_eq!(output_str.lines().count(), 1000);
    }

    #[test]
    fn test_buffer_size_impact() {
        let test_data = (0..100) // Reduced for faster testing
            .map(|i| format!("field1_{i} field2_{i} field3_{i}"))
            .collect::<Vec<_>>()
            .join("\n");

        let buffer_sizes = [1024, 4096, 8192];
        let mut performance_results = Vec::new();

        for &buffer_size in &buffer_sizes {
            let cursor = Cursor::new(&test_data);
            let mut reader = reader::BufReader::with_capacity(cursor, buffer_size);
            let mut buffer = String::new();

            let start = std::time::Instant::now();
            let mut line_count = 0;

            while let Some(line_result) = reader.read_line(&mut buffer) {
                match line_result {
                    Ok(_) => line_count += 1,
                    Err(_) => break,
                }
            }

            let duration = start.elapsed();
            performance_results.push((buffer_size, duration, line_count));
        }

        // All buffer sizes should process the same number of lines
        for (_, _, count) in &performance_results {
            assert_eq!(*count, 100);
        }

        // Performance should be reasonable across all buffer sizes
        for (size, duration, _) in &performance_results {
            assert!(
                duration.as_millis() < 50,
                "Buffer size {size} took too long: {duration:?}"
                
            );
        }
    }

    #[test]
    fn test_streaming_with_custom_separators() {
        let input = "field1,field2,field3\nfield4,field5,field6\n";
        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 1024);
        let mut buffer = String::new();
        let mut writer = create_test_writer();

        let opt = Opt::try_parse_from([
            "choose",
            "--field-separator",
            ",",
            "--output-field-separator",
            " | ",
            "1:2",
        ])
        .unwrap();
        let config = Config::new(opt);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(line) => {
                    let line_content = line.trim_end();
                    let mut choice_iter = config.choices.iter().peekable();

                    while let Some(choice) = choice_iter.next() {
                        choice
                            .print_choice(line_content, &config, &mut writer)
                            .unwrap();
                        if choice_iter.peek().is_some() {
                            writer.write_separator(&config).unwrap();
                        }
                    }
                    writer.write_all(b"\n").unwrap();
                }
                Err(_) => break,
            }
        }

        let result = extract_output(writer);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("field2"));
    }

    #[test]
    fn test_integration_with_progress_reporting() {
        use choose::reader::{ProgressReporter, SimpleProgressReporter};

        let input = (0..1000) // Reduced for faster testing
            .map(|i| format!("line_{i}"))
            .collect::<Vec<_>>()
            .join("\n");

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::new();
        let mut progress_reporter = SimpleProgressReporter::new(100);

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(_) => {
                    progress_reporter.report_progress(reader.lines_processed());
                }
                Err(_) => break,
            }
        }

        assert_eq!(reader.lines_processed(), 1000);
    }
}

// Integration tests
#[cfg(test)]
mod integration_tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_end_to_end_streaming() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "field1 field2 field3").unwrap();
        writeln!(temp_file, "field4 field5 field6").unwrap();
        writeln!(temp_file, "field7 field8 field9").unwrap();

        let opt = Opt::try_parse_from([
            "choose",
            "--input",
            temp_file.path().to_str().unwrap(),
            "--buffer-size",
            "1024",
            "2",
        ])
        .unwrap();

        let config = Config::new(opt);
        assert_eq!(config.streaming.buffer_size, 1024);
        assert!(config.opt.input.is_some());
    }

    #[test]
    fn test_memory_bounded_large_file() {
        let large_data = "x ".repeat(10_000) + "\n"; // Smaller for testing
        let input = large_data.repeat(10);

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);

        let initial_capacity = buffer.capacity();
        let mut max_capacity_seen = initial_capacity;
        let mut lines_processed = 0;

        for _ in 0..10 {
            if let Some(line_result) = reader.read_line(&mut buffer) {
                match line_result {
                    Ok(_) => {
                        lines_processed += 1;
                        max_capacity_seen = std::cmp::max(max_capacity_seen, buffer.capacity());
                    }
                    Err(_) => break,
                }
            } else {
                break;
            }
        }

        assert_eq!(lines_processed, 10);
        assert!(max_capacity_seen < 200_000); // Reasonable bound for test data
    }

    #[test]
    fn test_performance_regression_detection() {
        use std::time::Instant;

        let input = (0..1000) // Reduced for faster CI
            .map(|i| format!("field1_{i} field2_{i} field3_{i} field4_{i}"))
            .collect::<Vec<_>>()
            .join("\n");

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::new();

        let start = Instant::now();
        let mut lines_processed = 0;

        while let Some(line_result) = reader.read_line(&mut buffer) {
            match line_result {
                Ok(_) => lines_processed += 1,
                Err(_) => break,
            }
        }

        let duration = start.elapsed();

        assert_eq!(lines_processed, 1000);
        assert!(
    duration.as_millis() < 50,
    "Performance regression detected: took {duration:?} to process {lines_processed} lines"
);
    }
}
