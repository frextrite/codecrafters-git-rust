use std::fs;

use crate::{
    git::{Git, GitOps, GitOpsResult},
    object,
};

impl GitOps for Git {
    fn init(&self) -> GitOpsResult {
        fs::create_dir(".git")?;
        fs::create_dir(".git/objects")?;
        fs::create_dir(".git/refs")?;
        fs::write(".git/HEAD", "ref: refs/heads/main\n")?;
        Ok(())
    }

    fn cat_file(&self, sha: &str) -> GitOpsResult {
        let (dir, file) = sha.split_at(2);
        let blob_path = format!(".git/objects/{}/{}", dir, file);
        let blob = object::parse_from_file(&blob_path)?;
        assert!(matches!(blob.object_type, object::ObjectType::Blob));
        let content_str = std::str::from_utf8(&blob.content).map_err(|err| {
            anyhow::anyhow!("Failed to parse blob content as UTF-8 with error: {err}")
        })?;
        print!("{}", content_str);
        Ok(())
    }

    fn hash_object(&self, file_path: &str) -> GitOpsResult {
        let data = fs::read(file_path)?;
        let object = object::Object::new(object::ObjectType::Blob, data);
        let hash = object.store()?;
        let hash_hex: String = hash.0.iter().map(|b| format!("{:02x}", b)).collect();
        println!("{}", hash_hex);
        Ok(())
    }
}
