mod block_cipher;
mod cli_parser;
mod aes;

use clap::Parser;

fn main() {
    let opts = cli_parser::Options::parse();

    println!("{:?}", opts);

    match opts.command {
        cli_parser::Commands::Enc { plaintext_paths, flags } => {}
        cli_parser::Commands::Dec { ciphertext_paths, flags } => {}
    }
}