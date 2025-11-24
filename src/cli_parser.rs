use clap::{Args, ArgGroup, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about)]
pub struct Options {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short = 'v', long = "verbose")]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Enc {
        #[arg(num_args = 1..)]
        plaintext_paths: Vec<PathBuf>,

        #[command(flatten)]
        flags: Flags,
    },
    Dec {
        #[arg(num_args = 1..)]
        ciphertext_paths: Vec<PathBuf>,

        #[command(flatten)]
        flags: Flags,
    },
}

#[derive(Args, Clone, Debug)]
#[command(group(ArgGroup::new("k").required(true).args(["key", "key_file"])))]
#[command(group(ArgGroup::new("i").required(false).args(["init_vec", "init_vec_file"])))]
pub struct Flags {
    #[arg(short = 'p', long = "padding", default_value = "pkcs7")]
    pub padding: String,

    #[arg(short = 'm', long = "mode", default_value = "ecb")]
    pub mode: String,

    #[arg(short = 'o', long = "output")]
    pub output_path: Option<PathBuf>,

    #[arg(short = 'k', long = "key")]
    pub key: Option<String>,

    #[arg(short = 'K', long = "key-file")]
    pub key_file: Option<PathBuf>,

    #[arg(short = 'i', long = "init-vec")]
    pub init_vec: Option<String>,

    #[arg(short = 'I', long = "init-vec-file")]
    pub init_vec_file: Option<PathBuf>,
}

