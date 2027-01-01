use docx_rs::{read_docx, CustomProps, Docx, FromXML, Numberings, Paragraph, ReaderError, Run};
use std::io::Cursor;
use std::sync::mpsc;
use std::time::Duration;

// Bound the wait so that a missing end tag cannot hang the whole test run.
fn expect_xml_error(read: impl FnOnce() -> Result<(), ReaderError> + Send + 'static) {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || send.send(read()).unwrap());
    let result = receive
        .recv_timeout(Duration::from_secs(5))
        .expect("the part reader did not stop at EOF");
    assert!(
        matches!(result, Err(ReaderError::XMLReadError)),
        "{result:?}"
    );
}

fn package(part: &str, replacement: &[u8]) -> Vec<u8> {
    let mut xml = Docx::new()
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Body")))
        .build();
    match part {
        "relationships" => xml.document_rels = replacement.to_vec(),
        "body" => xml.document = replacement.to_vec(),
        _ => unreachable!(),
    }
    let mut bytes = Cursor::new(Vec::new());
    xml.pack(&mut bytes).unwrap();
    bytes.into_inner()
}

#[test]
fn unclosed_document_relationships_do_not_keep_the_reader_running() {
    let opening = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#;
    let complete = format!("{opening}</Relationships>\n");
    assert!(read_docx(&package("relationships", complete.as_bytes())).is_ok());
    let truncated = package("relationships", opening.as_bytes());
    expect_xml_error(move || read_docx(&truncated).map(drop));
}

#[test]
fn stops_after_text_or_inside_an_ignored_change() {
    for tail in ["<w:t>A &amp; B", "<w:rPr><w:rPrChange>"] {
        let part = format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r>{tail}"#
        );
        let bytes = package("body", part.as_bytes());
        expect_xml_error(move || read_docx(&bytes).map(drop));
    }
}

#[test]
fn stops_inside_both_numbering_definitions() {
    for part in ["<w:numbering><w:num>", "<w:numbering><w:abstractNum>"] {
        expect_xml_error(move || Numberings::from_xml(part.as_bytes()).map(drop));
    }
}

#[test]
fn stops_inside_a_custom_property() {
    let part = r#"<Properties><property name="Key"><vt:lpwstr>unfinished"#;
    expect_xml_error(move || CustomProps::from_xml(part.as_bytes()).map(drop));
}
