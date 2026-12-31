//! `asmongold_server --bind ADDRESS`: the game server, on ADDRESS (such as 127.0.0.1:8001).

use std::net::SocketAddr;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let address: SocketAddr = match args.as_slice() {
        [flag, address] if flag == "--bind" => match address.parse() {
            Ok(address) => address,
            Err(e) => {
                eprintln!("asmongold_server: {address}: {e}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            eprintln!("usage: asmongold_server --bind ADDRESS");
            return ExitCode::FAILURE;
        }
    };
    match server::run(address).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("asmongold_server: {e}");
            ExitCode::FAILURE
        }
    }
}
