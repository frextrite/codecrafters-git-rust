use crate::{
    cmd::args_parser::{parse_args, ArgsParserError, Command},
    git::{Git, GitOps},
};

#[derive(Debug)]
pub enum CmdLineExecutorError {
    ArgsParseError(ArgsParserError),
    OpsError(anyhow::Error), // TODO: Use a more specific error type
}

impl From<ArgsParserError> for CmdLineExecutorError {
    fn from(err: ArgsParserError) -> Self {
        CmdLineExecutorError::ArgsParseError(err)
    }
}

impl From<anyhow::Error> for CmdLineExecutorError {
    fn from(err: anyhow::Error) -> Self {
        CmdLineExecutorError::OpsError(err)
    }
}

// TODO: Check how this is even possible
impl From<CmdLineExecutorError> for anyhow::Error {
    fn from(err: CmdLineExecutorError) -> Self {
        match err {
            CmdLineExecutorError::ArgsParseError(e) => e.into(),
            CmdLineExecutorError::OpsError(e) => e,
        }
    }
}

pub struct CmdLineExecutor {
    args: Vec<String>,
    git: Git,
}

impl CmdLineExecutor {
    pub fn new(args: Vec<String>) -> Self {
        Self { args, git: Git }
    }

    pub fn execute(&self) -> Result<(), CmdLineExecutorError> {
        let command = parse_args(&self.args)?;
        match command {
            Command::Init => {
                self.git.init()?;
            }
            Command::CatFile { sha } => {
                self.git.cat_file(&sha)?;
            }
            Command::HashObject { file_path } => {
                self.git.hash_object(&file_path)?;
            }
        }
        Ok(())
    }
}
