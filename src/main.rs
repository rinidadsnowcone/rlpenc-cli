mod rlp;

use std::env;
use std::process::ExitCode;

fn run(args: &[String]) -> Result<String, rlp::RlpError> {
    if args.is_empty() {
        return Err(rlp::RlpError::EmptyInput);
    }
    let expression = args.join(" ");
    let item = rlp::parse_expression(&expression)?;
    Ok(rlp::to_hex(&rlp::encode(&item)))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("rlpenc: {err}");
            ExitCode::from(2)
        }
    }
}
