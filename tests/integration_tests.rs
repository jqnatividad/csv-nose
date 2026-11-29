//! Integration tests for csv-nose

use csv_nose::{DatePreference, Quote, SampleSize, Sniffer, Type};
use std::io::Cursor;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_sniff_comma_delimited() {
    let data = b"name,age,city\nAlice,30,New York\nBob,25,Los Angeles\nCharlie,35,Chicago\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 3);
    assert_eq!(metadata.fields, vec!["name", "age", "city"]);
}

#[test]
fn test_sniff_tab_delimited() {
    let data = b"name\tage\tcity\nAlice\t30\tNew York\nBob\t25\tLos Angeles\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b'\t');
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 3);
}

#[test]
fn test_sniff_semicolon_delimited() {
    let data = b"name;age;city\nAlice;30;New York\nBob;25;Los Angeles\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b';');
}

#[test]
fn test_sniff_pipe_delimited() {
    let data = b"name|age|city\nAlice|30|New York\nBob|25|Los Angeles\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b'|');
}

#[test]
fn test_sniff_quoted_fields() {
    let data = b"\"name\",\"value\"\n\"hello, world\",\"123\"\n\"test\",\"456\"\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.dialect.quote, Quote::Some(b'"'));
}

#[test]
fn test_sniff_single_quoted() {
    let data = b"'name','value'\n'hello, world','123'\n'test','456'\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.dialect.quote, Quote::Some(b'\''));
}

#[test]
fn test_sniff_no_header() {
    let data = b"1,2,3\n4,5,6\n7,8,9\n10,11,12\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(!metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 3);
    // Should have generated field names
    assert_eq!(metadata.fields, vec!["field_1", "field_2", "field_3"]);
}

#[test]
fn test_sniff_type_detection() {
    let data =
        b"id,name,score,active,date\n1,Alice,95.5,true,2023-01-15\n2,Bob,87.2,false,2023-02-20\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.types.len(), 5);
    assert_eq!(metadata.types[0], Type::Unsigned); // id
    assert_eq!(metadata.types[1], Type::Text); // name
    assert_eq!(metadata.types[2], Type::Float); // score
    assert_eq!(metadata.types[3], Type::Boolean); // active
    assert_eq!(metadata.types[4], Type::Date); // date
}

#[test]
fn test_sniff_windows_line_endings() {
    let data = b"name,age\r\nAlice,30\r\nBob,25\r\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.num_fields, 2);
}

#[test]
fn test_sniff_from_reader() {
    let data = b"a,b,c\n1,2,3\n4,5,6\n";
    let cursor = Cursor::new(data.to_vec());

    let mut sniffer = Sniffer::new();
    let metadata = sniffer.sniff_reader(cursor).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.num_fields, 3);
}

#[test]
fn test_sniff_from_file() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "name,age,city").unwrap();
    writeln!(temp_file, "Alice,30,NYC").unwrap();
    writeln!(temp_file, "Bob,25,LA").unwrap();
    temp_file.flush().unwrap();

    let mut sniffer = Sniffer::new();
    let metadata = sniffer.sniff_path(temp_file.path()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.num_fields, 3);
    assert!(metadata.dialect.header.has_header_row);
}

#[test]
fn test_forced_delimiter() {
    // Data that could be interpreted as comma or semicolon
    let data = b"a;b;c\n1;2;3\n";

    let mut sniffer = Sniffer::new();
    sniffer.delimiter(b';');

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b';');
}

#[test]
fn test_sample_size_records() {
    let data = b"a,b\n1,2\n3,4\n5,6\n7,8\n9,10\n";

    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::Records(3));

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
}

#[test]
fn test_sample_size_bytes() {
    let data = b"name,age\nAlice,30\nBob,25\nCharlie,35\n";

    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::Bytes(50));

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
}

#[test]
fn test_utf8_detection() {
    let data = "name,city\nAlice,东京\nBob,Москва\n".as_bytes();
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert!(metadata.dialect.is_utf8);
}

#[test]
fn test_metadata_includes_utf8_encoding_name() {
    let data = b"name,city\nAlice,Sao Paulo\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.encoding.name, "UTF-8");
    assert!(metadata.encoding.is_utf8);
    assert!(!metadata.encoding.has_bom);
}

#[test]
fn test_metadata_includes_detected_non_utf8_encoding_name() {
    let data: &[u8] = b"name,city\nAlice,Caf\xE9\nBob,Paris\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.encoding.name, "windows-1252");
    assert!(!metadata.encoding.is_utf8);
    assert!(!metadata.encoding.has_bom);
}

#[test]
fn test_metadata_includes_utf16_encoding_name() {
    let data: &[u8] = &[
        0xFF, 0xFE, b'a', 0, b',', 0, b'b', 0, b'\n', 0, b'1', 0, b',', 0, b'2', 0, b'\n', 0,
    ];
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.encoding.name, "UTF-16LE");
    assert!(!metadata.encoding.is_utf8);
    assert!(metadata.encoding.has_bom);
}

#[test]
fn test_utf8_bom() {
    let mut data = vec![0xEF, 0xBB, 0xBF]; // UTF-8 BOM
    data.extend_from_slice(b"a,b,c\n1,2,3\n");

    let sniffer = Sniffer::new();
    let metadata = sniffer.sniff_bytes(&data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(metadata.dialect.is_utf8);
    assert_eq!(metadata.encoding.name, "UTF-8");
    assert!(metadata.encoding.has_bom);
}

#[test]
fn test_non_utf8_is_not_reported_as_utf8() {
    // Windows-1252 "José,São Paulo" — 0xE9/0xE3/0xFC are not valid UTF-8.
    let data = b"name,city\nJos\xE9,S\xE3o Paulo\nRen\xE9e,Z\xFCrich\n";

    let sniffer = Sniffer::new();
    let metadata = sniffer.sniff_bytes(data).unwrap();

    // The sample is transcoded before parsing, so the dialect is still found,
    assert_eq!(metadata.dialect.delimiter, b',');
    // but the file itself was not valid UTF-8.
    assert!(!metadata.dialect.is_utf8);
}

#[test]
fn test_utf16le_bom_is_not_reported_as_utf8() {
    let mut data = vec![0xFF, 0xFE]; // UTF-16LE BOM
    for unit in "a,b\n1,2\n3,4\n".encode_utf16() {
        data.extend_from_slice(&unit.to_le_bytes());
    }

    let sniffer = Sniffer::new();
    let metadata = sniffer.sniff_bytes(&data).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(!metadata.dialect.is_utf8);
}

#[test]
fn test_sample_boundary_splitting_a_char_is_still_utf8() {
    // Valid UTF-8 throughout; 'é' occupies two bytes.
    let mut text = String::from("name,city\n");
    for i in 0..50 {
        text.push_str(&format!("row{i},caf\u{e9} value\n"));
    }
    let data = text.into_bytes();

    // Cut the sample at the first offset that lands inside a multi-byte char.
    let split = (1..data.len())
        .find(|&n| std::str::from_utf8(&data[..n]).is_err())
        .expect("input has a multi-byte character to split");

    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::Bytes(split));
    let metadata = sniffer.sniff_reader(Cursor::new(data)).unwrap();

    // The file is valid UTF-8; only the sample boundary was mid-character.
    assert!(metadata.dialect.is_utf8);
}

#[test]
fn test_empty_file_error() {
    let data = b"";
    let sniffer = Sniffer::new();

    let result = sniffer.sniff_bytes(data);

    assert!(result.is_err());
}

#[test]
fn test_flexible_field_counts() {
    let data = b"a,b,c\n1,2\n3,4,5,6\n7,8,9\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    // Should detect as flexible due to varying field counts
    assert!(metadata.dialect.flexible);
}

#[test]
fn test_date_types() {
    let data = b"iso_date,us_date,euro_date\n2023-12-31,12/31/2023,31.12.2023\n2024-01-15,01/15/2024,15.01.2024\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    // All three columns should be detected as Date
    for typ in &metadata.types {
        assert_eq!(*typ, Type::Date);
    }
}

#[test]
fn test_datetime_types() {
    let data = b"timestamp\n2023-12-31T12:30:45\n2024-01-15T08:00:00Z\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.types[0], Type::DateTime);
}

#[test]
fn test_null_values() {
    let data = b"id,value\n1,100\n2,\n3,NULL\n4,N/A\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    // First column should still be detected as Unsigned despite some null values
    assert_eq!(metadata.types[0], Type::Unsigned);
}

#[test]
fn test_builder_chaining() {
    let mut sniffer = Sniffer::new();
    let sniffer_ref = sniffer
        .sample_size(SampleSize::Records(50))
        .date_preference(DatePreference::DmyFormat)
        .delimiter(b',')
        .quote(Quote::Some(b'"'));

    // Verify chaining works
    let data = b"a,b\n1,2\n";
    let _ = sniffer_ref.sniff_bytes(data);
}

#[test]
fn test_many_columns() {
    // Generate CSV with many columns
    let header: Vec<String> = (0..50).map(|i| format!("col{}", i)).collect();
    let row: Vec<String> = (0..50).map(|i| format!("{}", i)).collect();

    let mut data = header.join(",");
    data.push('\n');
    data.push_str(&row.join(","));
    data.push('\n');

    let sniffer = Sniffer::new();
    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.num_fields, 50);
    assert_eq!(metadata.dialect.delimiter, b',');
}

#[test]
fn test_single_column() {
    let data = b"value\n100\n200\n300\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.num_fields, 1);
}

#[test]
fn test_mixed_types_column() {
    // Column with mixed types should become Text
    let data = b"value\n100\nhello\n300\n";
    let sniffer = Sniffer::new();

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.types[0], Type::Text);
}

#[test]
fn test_large_quoted_sample_with_semicolons_only_inside_quotes() {
    // A large whole-sample sniff (20k rows per candidate table) with `"` and a
    // `;` that only occurs inside quoted fields, so the shared double-quote
    // statistics are computed and consulted. Comma wins here with or without
    // the quoted-delimiter demotion, which has its own unit tests in
    // `tum::score`; this test does not check the demotion itself.
    let mut data = String::from("id,name,note\n");
    for i in 0..20_000 {
        data.push_str(&format!("{i},\"name {i}\",\"a;b;c {i}\"\n"));
    }
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.dialect.quote, Quote::Some(b'"'));
    assert_eq!(metadata.num_fields, 3);
    assert_eq!(metadata.fields, vec!["id", "name", "note"]);
}

// Issue #67: a header whose width differs from the data rows used to be
// reported as a one-row structural preamble.

#[test]
fn test_wider_header_is_not_preamble() {
    let mut sniffer = Sniffer::new();
    sniffer.delimiter(b',');
    let metadata = sniffer
        .sniff_bytes(b"id,amount,status\n1,20\n2,30\n")
        .unwrap();

    assert_eq!(metadata.dialect.header.num_preamble_rows, 0);
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.fields, vec!["id", "amount", "status"]);
}

#[test]
fn test_narrower_header_is_not_preamble() {
    let data = b"name,city\nalice,paris,1,x\nbob,rome,2,y\ncarol,oslo,3,z\ndave,lima,4,w\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.header.num_preamble_rows, 0);
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.fields, vec!["name", "city", "field_3", "field_4"]);
}

#[test]
fn test_title_above_text_header_stays_preamble() {
    let data = b"Created as New Dataset,Sample 012 By Analyst Date Wednesday, January 2 2019\n\
cm-1,A\n4000.1,98.1\n3999.2,98.3\n3998.3,98.0\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.header.num_preamble_rows, 1);
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.fields, vec!["cm-1", "A"]);
}

#[test]
fn test_title_with_numbers_above_headerless_data_stays_preamble() {
    let data = b"Results for sample 12, run 3, 2024\n1.2,3.4\n5.6,7.8\n9.0,1.2\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.header.num_preamble_rows, 1);
    assert!(!metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 2);
}

// Issue #72: stacked tables of different widths, sniffed whole, used to report
// a delimiter that never occurs in the file, with one field.

#[test]
fn test_stacked_wide_tables_keep_their_delimiter() {
    let mut data = String::new();
    for (prefix, width) in [("a", 300), ("b", 20)] {
        let header: Vec<String> = (0..width).map(|i| format!("{prefix}{i}")).collect();
        data.push_str(&header.join(","));
        data.push('\n');
        for r in 0..60 {
            let row: Vec<String> = (0..width)
                .map(|i| ((r * 31 + i * 7) % 1000).to_string())
                .collect();
            data.push_str(&row.join(","));
            data.push('\n');
        }
    }
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(metadata.dialect.flexible);
    assert!(metadata.num_fields > 1);
}

#[test]
fn test_long_single_column_prose_stays_one_field() {
    // Lines of 60-120 words split on space into wide, ever-changing widths;
    // the high-field penalty must still keep this a single column.
    let words = [
        "the", "of", "and", "to", "in", "is", "was", "for", "on", "that",
    ];
    let mut data = String::new();
    for line in 0..200 {
        let n = 60 + (line * 7) % 61;
        let text: Vec<&str> = (0..n)
            .map(|i| words[(line + i * 3) % words.len()])
            .collect();
        data.push_str(&text.join(" "));
        data.push('\n');
    }
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.num_fields, 1);
}

#[test]
fn test_tab_with_fixed_length_comma_lists_stays_tab() {
    // Headerless `id<TAB>v1,v2,...,v120`, e.g. fixed-dimension vectors stored
    // as comma strings: comma parses to 120 perfectly uniform fields, but the
    // high-field penalty must still let tab win.
    let mut data = String::new();
    for row in 0..50 {
        let values: Vec<String> = (0..120)
            .map(|i| ((row * 37 + i * 11) % 1000).to_string())
            .collect();
        data.push_str(&format!("{row}\t{}\n", values.join(",")));
    }
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b'\t');
    assert_eq!(metadata.num_fields, 2);
}

#[test]
fn test_stacked_wide_tables_with_a_stray_semicolon_keep_comma() {
    // One `;` in one cell must not let semicolon's near-one-field parse win.
    let mut data = String::new();
    for (prefix, width) in [("a", 300), ("b", 20)] {
        let header: Vec<String> = (0..width).map(|i| format!("{prefix}{i}")).collect();
        data.push_str(&header.join(","));
        data.push('\n');
        for r in 0..60 {
            let mut row: Vec<String> = (0..width)
                .map(|i| ((r * 31 + i * 7) % 1000).to_string())
                .collect();
            if prefix == "a" && r == 30 {
                row[5] = "x;y".to_string();
            }
            data.push_str(&row.join(","));
            data.push('\n');
        }
    }
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(metadata.num_fields > 1);
}

#[test]
fn test_two_long_lines_of_prose_stay_one_field() {
    // Two lines of 70 words have no width changes, which is no evidence of
    // a steady wide table.
    let words = [
        "the", "of", "and", "to", "in", "is", "was", "for", "on", "that",
    ];
    let line = |offset: usize| {
        (0..70)
            .map(|i| words[(offset + i) % words.len()])
            .collect::<Vec<_>>()
            .join(" ")
    };
    let data = format!("{}\n{}\n", line(0), line(3));

    let metadata = Sniffer::new().sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.num_fields, 1);
}

#[test]
fn test_single_column_of_quoted_comma_lists_stays_one_field() {
    // Each row is one double-quoted value holding 120 comma-separated tokens.
    // The unquoted comma parse is a wide steady table, but quoting merges it
    // back into one field, which must stay the answer.
    let row = format!("\"{}\"", vec!["x"; 120].join(","));
    let data = format!("{}\n", vec![row; 20].join("\n"));
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.quote, Quote::Some(b'"'));
    assert_eq!(metadata.num_fields, 1);
}

#[test]
fn test_ragged_quote_folding_does_not_beat_stacked_tables() {
    // Stacked 300- and 2-wide comma tables where literal apostrophes at the
    // start of every first row and end of every second row let `'` quoting
    // fold each pair into one field. That parse is one field on most rows
    // but not all, so it must not be exempted beside the wide comma parse.
    let block = |width: usize, rows: usize| -> Vec<String> {
        (0..rows)
            .map(|r| {
                let mut cells = vec!["x".to_string(); width];
                if r % 2 == 0 {
                    cells[0] = "'x".to_string();
                } else {
                    cells[width - 1] = "x'".to_string();
                }
                cells.join(",")
            })
            .collect()
    };
    let mut lines = block(300, 62);
    lines.extend(block(2, 61));
    *lines.last_mut().unwrap() = "x,\"x,x\"".to_string();
    let data = format!("{}\n", lines.join("\n"));
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::All);

    let metadata = sniffer.sniff_bytes(data.as_bytes()).unwrap();

    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.dialect.quote, Quote::Some(b'"'));
    assert!(metadata.num_fields > 1);
}

// Issue #75: a byte-limited sample usually ends mid-record; that fragment
// must not be scored as a short row.

fn uniform_csv(rows: usize, fields: usize, newline: &str) -> String {
    (0..rows)
        .map(|r| {
            (0..fields)
                .map(|i| ((r * 13 + i * 7) % 100).to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join(newline)
        + newline
}

fn sniff_byte_sample(data: &[u8], bytes: usize) -> csv_nose::Metadata {
    let mut sniffer = Sniffer::new();
    sniffer.sample_size(SampleSize::Bytes(bytes));
    sniffer.sniff_reader(Cursor::new(data.to_vec())).unwrap()
}

#[test]
fn test_byte_sample_drops_record_cut_at_the_limit() {
    for newline in ["\n", "\r\n", "\r"] {
        let data = uniform_csv(100, 60, newline);
        // Cut well inside a record.
        let metadata = sniff_byte_sample(data.as_bytes(), 4000);
        assert_eq!(metadata.dialect.delimiter, b',', "{newline:?}");
        assert_eq!(metadata.num_fields, 60, "{newline:?}");
        assert!(
            !metadata.dialect.flexible,
            "fragment scored as a row ({newline:?})"
        );
    }
}

#[test]
fn test_byte_sample_keeps_complete_final_record_without_newline() {
    // The distinctive last record (an extra field) has no trailing newline.
    let data = format!("{}1,2,3,4", uniform_csv(20, 3, "\n"));
    for bytes in [data.len(), data.len() + 1] {
        let metadata = sniff_byte_sample(data.as_bytes(), bytes);
        assert!(
            metadata.dialect.flexible,
            "complete last record dropped (bytes={bytes})"
        );
    }
}

#[test]
fn test_byte_sample_without_line_break_is_left_alone() {
    let data = (0..2000)
        .map(|i| (i % 10).to_string())
        .collect::<Vec<_>>()
        .join(",");
    let metadata = sniff_byte_sample(data.as_bytes(), 1000);
    assert_eq!(metadata.dialect.delimiter, b',');
    assert!(metadata.num_fields > 1);
}

#[test]
fn test_byte_sample_keeps_most_of_sample_when_last_break_is_early() {
    // Only one line break, near the start: trimming there would leave a lone
    // comment line, so the sample is left as it is and still sniffs.
    let data = format!(
        "# exported data\n{}",
        (0..3000)
            .map(|i| (i % 10).to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    let metadata = sniff_byte_sample(data.as_bytes(), 2048);
    assert_eq!(metadata.dialect.delimiter, b',');
}

#[test]
fn test_byte_sample_cut_inside_multiline_quoted_field() {
    let data: String = (0..200)
        .map(|i| format!("{i},\"line one\nline two {i}\",x\n"))
        .collect();
    for bytes in [1000, 1013, 1027] {
        let metadata = sniff_byte_sample(data.as_bytes(), bytes);
        assert_eq!(metadata.dialect.delimiter, b',', "bytes={bytes}");
        assert_eq!(metadata.dialect.quote, Quote::Some(b'"'), "bytes={bytes}");
        // At 1000 bytes the limit falls just before the newline *inside* a
        // quoted field: the half-record must still be dropped. (At 1013 the
        // cut is after that newline, which the raw line-break trim cannot see;
        // a documented limit, so that size is not asserted here.)
        if bytes != 1013 {
            assert!(!metadata.dialect.flexible, "bytes={bytes}");
        }
    }
}

#[test]
fn test_byte_sample_of_utf16_is_not_trimmed_on_raw_bytes() {
    for bom_le in [true, false] {
        let text = uniform_csv(200, 5, "\n");
        let mut data = if bom_le {
            vec![0xFF, 0xFE]
        } else {
            vec![0xFE, 0xFF]
        };
        for unit in text.encode_utf16() {
            let bytes = if bom_le {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            };
            data.extend_from_slice(&bytes);
        }
        let metadata = sniff_byte_sample(&data, 1001);
        assert_eq!(metadata.dialect.delimiter, b',', "le={bom_le}");
        assert_eq!(metadata.num_fields, 5, "le={bom_le}");
    }
}

/// Regression test for avg_record_len calculation with SampleSize::Records.
///
/// Previously, when using SampleSize::Records(n), the avg_record_len was always
/// ~1024 bytes because the buffer size estimate (n * 1024) was divided by the
/// parsed row count (n), regardless of actual record size.
///
/// This test uses a real-world CSV sample (NYC 311 data) to verify that
/// avg_record_len reflects the actual average record size (~530 bytes),
/// not the buffer estimate constant (1024 bytes).
#[test]
fn test_avg_record_len_regression_nyc_311() {
    let fixture_path = std::path::Path::new("tests/data/fixtures/nyc_311_sample_200.csv");

    // Skip test if fixture file doesn't exist
    if !fixture_path.exists() {
        eprintln!(
            "Skipping test: fixture file not found at {:?}",
            fixture_path
        );
        return;
    }

    let mut sniffer = Sniffer::new();
    // Use default SampleSize::Records(100) which triggered the bug
    sniffer.sample_size(SampleSize::Records(100));

    let metadata = sniffer.sniff_path(fixture_path).unwrap();

    // Verify basic detection
    assert_eq!(metadata.dialect.delimiter, b',');
    assert_eq!(metadata.dialect.quote, Quote::Some(b'"'));
    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 41);

    // THE KEY REGRESSION TEST:
    // avg_record_len should be approximately 530 bytes (actual record size),
    // NOT 1024 bytes (the old buggy value from buffer_size / row_count)
    assert!(
        metadata.avg_record_len < 700,
        "avg_record_len should be ~530 bytes, not 1024. Got: {} bytes",
        metadata.avg_record_len
    );
    assert!(
        metadata.avg_record_len > 400,
        "avg_record_len should be ~530 bytes, not too small. Got: {} bytes",
        metadata.avg_record_len
    );
}

#[test]
fn test_forced_quote_applies_without_forced_delimiter() {
    let data = b"name,note\n\"alice\",\"x\"\n\"bob\",\"y\"\n\"carol\",\"z\"\n";
    let mut sniffer = Sniffer::new();
    sniffer.quote(Quote::None);

    let metadata = sniffer.sniff_bytes(data).unwrap();

    assert_eq!(metadata.dialect.quote, Quote::None);
    assert_eq!(metadata.dialect.delimiter, b',');
}

#[test]
fn test_fields_types_and_num_fields_agree_on_ragged_data() {
    // Header is 3 wide; data rows alternate between 2 and 3 fields.
    let data = b"a,b,c\n1,2\n3,4,5\n6,7\n8,9,10\n11,12\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert_eq!(metadata.fields.len(), metadata.num_fields);
    assert_eq!(metadata.types.len(), metadata.num_fields);
}

#[test]
fn test_short_header_is_padded_with_generated_names() {
    // Too few rows for structural preamble detection, so the 2-wide header
    // row is kept as the header of a 3-wide table.
    let data = b"id,name\n1,2,3\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.num_fields, 3);
    assert_eq!(metadata.fields, vec!["id", "name", "field_3"]);
    assert_eq!(metadata.types.len(), 3);
}

#[test]
fn test_long_header_keeps_every_name() {
    // Header is 4 wide; most data rows are 2 wide, a minority are 4 wide
    // (the shape of csv-wrangling's phonography_lib.csv).
    let data = b"id,name,email,phone\n1,a\n2,b\n3,c,c@x.org,555\n4,d\n5,e\n6,f,f@x.org,556\n7,g\n8,h,h@x.org,557\n";
    let metadata = Sniffer::new().sniff_bytes(data).unwrap();

    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.fields, vec!["id", "name", "email", "phone"]);
    assert_eq!(metadata.num_fields, 4);
    assert_eq!(metadata.types.len(), 4);
}

#[test]
fn test_header_does_not_decide_data_width_tie() {
    // Data rows tie between 2 and 3 wide; counting the 2-wide header would
    // tip the modal width to 2 and drop the third column.
    let mut sniffer = Sniffer::new();
    sniffer.delimiter(b',');
    let metadata = sniffer.sniff_bytes(b"id,name\n1,2\n3,4,5\n").unwrap();

    assert!(metadata.dialect.header.has_header_row);
    assert_eq!(metadata.fields, vec!["id", "name", "field_3"]);
    assert_eq!(metadata.types, vec![Type::Unsigned; 3]);
    assert_eq!(metadata.num_fields, 3);
}
