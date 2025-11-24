use std::path::{Path, PathBuf};
use std::io::Error;

pub trait Cipher<const BLOCK_SZ: usize> {
    fn encrypt_block(&self, inout: &mut [u8; BLOCK_SZ]);
    fn decrypt_block(&self, inout: &mut [u8; BLOCK_SZ]);
}

pub trait Padding<const BLOCK_SZ: usize> {
    fn pad(&self, input: &[u8]) -> Vec<u8>;
    fn unpad(&self, input: &[u8]) -> Result<&[u8], Error>;
}

pub trait Mode<const BLOCK_SZ: usize> {
    fn initialize_mode(&mut self);
    fn encrypt_chunk<C: Cipher<BLOCK_SZ>>(&mut self, target: &mut [u8], cipher: &C);
    fn decrypt_chunk<C: Cipher<BLOCK_SZ>>(&mut self, target: &mut [u8], cipher: &C);
}

pub fn encrypt_files<const B: usize, C, P, M>(paths: &[PathBuf], cipher: &C, padding: &P, mode: &mut M, verbose: bool) -> Result<(), Error>
where C: Cipher<B>, P: Padding<B>, M: Mode<B>
{}

pub fn decrypt_files<const B: usize, C, P, M>(paths: &[PathBuf], cipher: &C, padding: &P, mode: &mut M, verbose: bool) -> Result<(), Error>
where C: Cipher<B>, P: Padding<B>, M: Mode<B>
{}

pub fn encrypt_one_file<const B: usize, C, P, M>(path: &Path, cipher: &C, padding: &P, mode: &mut M) -> Result<(), Error>
where C: Cipher<B>, P: Padding<B>, M: Mode<B>
{}

pub fn decrypt_one_file<const B: usize, C, P, M>(path: &Path, cipher: &C, padding: &P, mode: &mut M) -> Result<(), Error>
where C: Cipher<B>, P: Padding<B>, M: Mode<B>
{}
