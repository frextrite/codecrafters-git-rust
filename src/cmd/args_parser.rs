#[derive(Debug)]
pub enum ArgsParserError {
    InvalidCommand,
    MissingArgument(String),
    UnknownArgument(String),
}

impl From<ArgsParserError> for anyhow::Error {
    fn from(err: ArgsParserError) -> Self {
        match err {
            ArgsParserError::InvalidCommand => {
                anyhow::anyhow!("Invalid command: No command provided")
            }
            ArgsParserError::MissingArgument(msg) => {
                anyhow::anyhow!("Missing argument: {}", msg)
            }
            ArgsParserError::UnknownArgument(arg) => {
                anyhow::anyhow!("Unknown argument: {}", arg)
            }
        }
    }
}

pub enum Command {
    Init,
    CatFile { sha: String },
    HashObject { file_path: String },
}

pub fn parse_args(args: &[String]) -> Result<Command, ArgsParserError> {
    if args.is_empty() {
        return Err(ArgsParserError::InvalidCommand);
    }

    if args.len() < 2 {
        return Err(ArgsParserError::MissingArgument(
            "No command provided".to_string(),
        ));
    }

    let command = args[1].as_str();
    let command_args = &args[2..];
    match command {
        "init" => Ok(parse_init()),
        "cat-file" => parse_cat_file(command_args),
        "hash-object" => parse_hash_object(command_args),
        _ => Err(ArgsParserError::UnknownArgument(command.to_string())),
    }
}

fn parse_init() -> Command {
    Command::Init
}

fn parse_cat_file(command_args: &[String]) -> Result<Command, ArgsParserError> {
    if command_args.len() < 2 {
        return Err(ArgsParserError::MissingArgument(
            "Not enough arguments for cat-file".to_string(),
        ));
    }
    match command_args[0].as_str() {
        "-p" => Ok(Command::CatFile {
            sha: command_args[1].clone(),
        }),
        arg => Err(ArgsParserError::UnknownArgument(arg.to_string())),
    }
}

fn parse_hash_object(command_args: &[String]) -> Result<Command, ArgsParserError> {
    if command_args.len() < 2 {
        return Err(ArgsParserError::MissingArgument(
            "Not enough arguments for hash-object".to_string(),
        ));
    }
    match command_args[0].as_str() {
        "-w" => Ok(Command::HashObject {
            file_path: command_args[1].clone(),
        }),
        arg => Err(ArgsParserError::UnknownArgument(arg.to_string())),
    }
}
