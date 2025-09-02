#[cfg(test)]
mod integration_tests {
    use choose::{Config, Opt, reader};
    use clap::Parser;
    use std::io::{Cursor, Write};
    use tempfile::NamedTempFile;

    #[test]
    fn test_end_to_end_streaming() {
        // Create temporary input file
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

        // Verify file input configuration
        assert!(config.opt.input.is_some());
    }

    #[test]
    fn test_memory_bounded_large_file() {
        // Test that memory usage stays bounded even with large files
        let large_data = "x ".repeat(100_000) + "\n";
        let input = large_data.repeat(1000); // 100MB+ of data

        let cursor = Cursor::new(input);
        let mut reader = reader::BufReader::with_capacity(cursor, 8192);
        let mut buffer = String::with_capacity(1024);

        let initial_capacity = buffer.capacity();
        let mut max_capacity_seen = initial_capacity;
        let mut lines_processed = 0;

        // Process first 10 lines to test memory behavior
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
        // Memory should not have grown excessively
        assert!(max_capacity_seen < 1_000_000); // Less than 1MB buffer growth
    }

    #[test]
    fn test_performance_regression_detection() {
        use std::time::Instant;

        let input = (0..10000)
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

        assert_eq!(lines_processed, 10000);
        // Performance regression test - should process 10k lines quickly
        assert!(
    duration.as_millis() < 200,
    "Performance regression detected: took {duration:?} to process {lines_processed} lines"
);
    }
}
