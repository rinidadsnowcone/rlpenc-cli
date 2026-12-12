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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_cli_expression() {
        let args = vec!["0x01,0x02,0x03".to_string()];
        assert_eq!(run(&args).unwrap(), "0xc3010203");
    }

    #[test]
    fn joins_multiple_arguments() {
        let args = vec!["0x01,".to_string(), "0x02".to_string()];
        assert_eq!(run(&args).unwrap(), "0xc20102");
    }

    #[test]
    fn rejects_empty_arguments() {
        assert!(run(&[]).is_err());
    }
}
