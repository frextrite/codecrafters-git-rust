#[derive(Debug)]
pub enum ObjectParseError {
    InvalidFormat(String),
}

#[derive(Debug)]
pub struct UncheckedHeader<'a> {
    pub object_type: &'a str,
    pub content_len: usize,
}

#[derive(Debug)]
pub struct UncheckedObject<'a> {
    pub header: UncheckedHeader<'a>,
    pub content: &'a [u8],
}

pub fn parse_object(data: &[u8]) -> Result<UncheckedObject<'_>, ObjectParseError> {
    let null_pos = data
        .iter()
        .position(|&b| b == 0)
        .ok_or(ObjectParseError::InvalidFormat(
            "Unable to find null byte delimiter".to_string(),
        ))?;
    let header_str = std::str::from_utf8(&data[..null_pos]).map_err(|err| {
        ObjectParseError::InvalidFormat(format!("Failed to parse header with error: {err}"))
    })?;
    let header = parse_header(header_str)?;
    let content = &data[null_pos + 1..];
    Ok(UncheckedObject { header, content })
}

fn parse_header(header: &str) -> Result<UncheckedHeader<'_>, ObjectParseError> {
    let (object_str, content_len) =
        header
            .split_once(" ")
            .ok_or(ObjectParseError::InvalidFormat(
                "Error while decoding header".to_string(),
            ))?;
    let content_len: usize = content_len.parse().map_err(|err| {
        ObjectParseError::InvalidFormat(format!(
            "Failed to parse \"{content_len}\" as content length with error: {err}",
        ))
    })?;
    Ok(UncheckedHeader {
        object_type: object_str,
        content_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_object_valid() {
        let data = b"blob 11\0hello world";
        let object = parse_object(data).unwrap();
        assert_eq!(object.header.object_type, "blob");
        assert_eq!(object.header.content_len, 11);
        assert_eq!(object.content, b"hello world");
    }

    #[test]
    fn test_parse_object_empty_content() {
        let data = b"blob 0\0";
        let object = parse_object(data).unwrap();
        assert_eq!(object.header.object_type, "blob");
        assert_eq!(object.header.content_len, 0);
        assert_eq!(object.content, b"");
    }

    #[test]
    fn test_parse_object_invalid_content_len() {
        let data = b"blob 5\0hello world";
        let object = parse_object(data).unwrap();
        assert_eq!(object.header.object_type, "blob");
        assert_eq!(object.header.content_len, 5);
        assert_eq!(object.content, b"hello world");
    }

    #[test]
    fn test_parse_object_invalid_format() {
        let data = b"invalid_header_without_null_byte";
        let err = parse_object(data).unwrap_err();
        assert!(matches!(err, ObjectParseError::InvalidFormat(_)));
    }

    #[test]
    fn test_parse_header() {
        let header_str = "commit 123";
        let header = parse_header(header_str).unwrap();
        assert_eq!(header.object_type, "commit");
        assert_eq!(header.content_len, 123);
    }

    #[test]
    fn test_parse_header_invalid_format() {
        let header_str = "invalid_header_without_space";
        let err = parse_header(header_str).unwrap_err();
        assert!(matches!(err, ObjectParseError::InvalidFormat(_)));
    }

    #[test]
    fn test_parse_header_invalid_content_length() {
        let header_str = "blob not_a_number";
        let err = parse_header(header_str).unwrap_err();
        assert!(matches!(err, ObjectParseError::InvalidFormat(_)));
    }

    #[test]
    fn test_parse_header_multiple_spaces() {
        let header_str = "tree 42 extra_data";
        let err = parse_header(header_str).unwrap_err();
        assert!(matches!(err, ObjectParseError::InvalidFormat(_)));
    }
}
