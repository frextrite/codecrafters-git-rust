pub mod ops;

pub struct Git;

pub type GitOpsResult = Result<(), anyhow::Error>;

pub trait GitOps {
    fn init(&self) -> GitOpsResult;
    fn cat_file(&self, sha: &str) -> GitOpsResult;
    fn hash_object(&self, file_path: &str) -> GitOpsResult;
}
