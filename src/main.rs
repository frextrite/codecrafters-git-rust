#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;

use codecrafters_git::cmd::executor::CmdLineExecutor;

fn main() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let executor = CmdLineExecutor::new(args);
    executor.execute()?;
    Ok(())
}
