use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use flate2::{write::ZlibEncoder, Compression};
use sha1::{Digest, Sha1};

use crate::object::{parser::pack_object, Object, ObjectHash};

#[derive(Debug)]
pub enum ObjectWriteError {
    Io(std::io::Error),
    Generic(String),
}

pub struct ObjectWriter<'a> {
    object: &'a Object,
}

impl<'a> ObjectWriter<'a> {
    pub fn new(object: &'a Object) -> ObjectWriter<'a> {
        ObjectWriter { object }
    }

    pub fn write_to_disk(self) -> Result<ObjectHash, ObjectWriteError> {
        let serialized_object = self.serialize();
        let hash = Self::compute_hash(&serialized_object);
        let path = Self::get_path(&hash)?;

        let bytes = Self::compress_data(&serialized_object)?;
        fs::write(path, bytes).map_err(ObjectWriteError::Io)?;

        Ok(hash)
    }

    fn serialize(&self) -> Vec<u8> {
        let unchecked = self.object.as_unchecked();
        pack_object(unchecked)
    }

    fn compute_hash(object: &[u8]) -> ObjectHash {
        let mut hasher = Sha1::new();
        hasher.update(object);
        let result = hasher.finalize();
        let mut hash_bytes = [0u8; 20];
        hash_bytes.copy_from_slice(&result[..20]);
        ObjectHash(hash_bytes)
    }

    fn get_path(hash: &ObjectHash) -> Result<PathBuf, ObjectWriteError> {
        let hash_hex: String = hash.0.iter().map(|b| format!("{:02x}", b)).collect();
        let (dir, file) = hash_hex.split_at(2);
        let dir_path = Path::new(".git/objects").join(dir);
        if !dir_path.exists() {
            fs::create_dir_all(&dir_path).map_err(ObjectWriteError::Io)?;
        }
        let path = dir_path.join(file);
        Ok(path)
    }

    fn compress_data(data: &[u8]) -> Result<Vec<u8>, ObjectWriteError> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).map_err(ObjectWriteError::Io)?;
        encoder.finish().map_err(ObjectWriteError::Io)
    }
}
