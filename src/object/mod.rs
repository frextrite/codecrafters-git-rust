use std::{io::Read, str::FromStr};

use flate2::read::ZlibDecoder;

use crate::object::{
    parser::{ObjectParseError, UncheckedHeader, UncheckedObject},
    writer::{ObjectWriteError, ObjectWriter},
};

mod parser;
mod writer;

#[derive(Debug)]
pub enum ObjectError {
    Io(std::io::Error),
    Decode(std::io::Error),
    InvalidHeaderType(String),
    InvalidFormat(ObjectParseError),
    ContentLengthMismatch { expected: usize, actual: usize },
    WriteError(ObjectWriteError),
}

impl std::error::Error for ObjectError {}

impl std::fmt::Display for ObjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ObjectError::Io(err) => write!(f, "IO error: {}", err),
            ObjectError::Decode(err) => write!(f, "Decode error: {}", err),
            ObjectError::InvalidHeaderType(msg) => write!(f, "Invalid header type: {}", msg),
            ObjectError::InvalidFormat(err) => write!(f, "Invalid format: {:?}", err),
            ObjectError::ContentLengthMismatch { expected, actual } => write!(
                f,
                "Content length mismatch: expected {}, got {}",
                expected, actual
            ),
            ObjectError::WriteError(err) => write!(f, "Write error: {:?}", err),
        }
    }
}

#[derive(Debug)]
pub enum ObjectType {
    Blob,
    Tree,
    Commit,
}

impl std::str::FromStr for ObjectType {
    type Err = crate::object::ObjectError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "blob" => Ok(ObjectType::Blob),
            "tree" => Ok(ObjectType::Tree),
            "commit" => Ok(ObjectType::Commit),
            _ => Err(ObjectError::InvalidHeaderType(format!(
                "Unknown object type: {s}"
            ))),
        }
    }
}

impl ObjectType {
    pub fn as_str(&self) -> &str {
        match self {
            ObjectType::Blob => "blob",
            ObjectType::Tree => "tree",
            ObjectType::Commit => "commit",
        }
    }
}

pub struct ObjectHash(pub [u8; 20]);

#[derive(Debug)]
pub struct Object {
    pub object_type: ObjectType,
    pub content: Vec<u8>,
}

impl Object {
    pub fn new(object_type: ObjectType, content: Vec<u8>) -> Self {
        Self {
            object_type,
            content,
        }
    }

    pub fn store(&self) -> Result<ObjectHash, ObjectError> {
        let writer = ObjectWriter::new(self);
        let hash = writer.write_to_disk().map_err(ObjectError::WriteError)?;
        Ok(hash)
    }

    fn as_unchecked(&self) -> UncheckedObject<'_> {
        UncheckedObject {
            header: UncheckedHeader {
                object_type: self.object_type.as_str(),
                content_len: self.content.len(),
            },
            content: &self.content,
        }
    }
}

pub fn parse_from_file(path: &str) -> Result<Object, ObjectError> {
    let file = std::fs::File::open(path).map_err(ObjectError::Io)?;
    let data = {
        let mut decoder = ZlibDecoder::new(file);
        let mut decoded_data = Vec::new();
        decoder
            .read_to_end(&mut decoded_data)
            .map_err(ObjectError::Decode)?;
        decoded_data
    };
    unpack_into_object(&data)
}

fn unpack_into_object(data: &[u8]) -> Result<Object, ObjectError> {
    let unchecked = parser::unpack_into_object(data).map_err(ObjectError::InvalidFormat)?;
    let object_type = ObjectType::from_str(unchecked.header.object_type)?;
    if unchecked.content.len() != unchecked.header.content_len {
        return Err(ObjectError::ContentLengthMismatch {
            expected: unchecked.header.content_len,
            actual: unchecked.content.len(),
        });
    }
    Ok(Object {
        object_type,
        content: unchecked.content.to_vec(),
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_unpack_into_object_valid() {
        let data = b"blob 11\0hello world";
        let object = unpack_into_object(data).unwrap();
        match object.object_type {
            ObjectType::Blob => {}
            _ => panic!("Expected Blob type"),
        }
        assert_eq!(object.content, b"hello world");
    }

    #[test]
    fn test_unpack_into_object_invalid_format() {
        let data = b"invalid_format";
        let err = unpack_into_object(data).unwrap_err();
        assert!(matches!(err, ObjectError::InvalidFormat(_)));
    }

    #[test]
    fn test_unpack_into_object_invalid_type() {
        let data = b"unknown 5\0hello";
        let err = unpack_into_object(data).unwrap_err();
        assert!(matches!(err, ObjectError::InvalidHeaderType(_)));
    }

    #[test]
    fn test_unpack_into_object_content_length_mismatch() {
        let data = b"blob 10\0hello";
        let err = unpack_into_object(data).unwrap_err();
        match err {
            ObjectError::ContentLengthMismatch { expected, actual } => {
                assert_eq!(expected, 10);
                assert_eq!(actual, 5);
            }
            _ => panic!("Expected ContentLengthMismatch error"),
        }
    }
}
