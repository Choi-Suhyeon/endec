use crate::block_cipher;

pub type AESState = [u8; 16];
pub type Key128 = [u8; 16];
pub type Key192 = [u8; 24];
pub type Key256 = [u8; 32];

pub enum AESMasterKey { Mk128(Key128), Mk192(Key192), Mk256(Key256) }

pub struct AES { master_key: MasterKey, round_keys: RoundKeys }

impl AES {
    pub fn from_master_key(key: AESMasterKey) -> Self {
        let mk = MasterKey::from(key);

        AES { round_keys: wrapper::schedule_key(&mk), master_key: mk }
    }
}

impl block_cipher::Cipher<16> for AES {
    fn encrypt_block(&self, inout: &mut AESState) {
        match self.round_keys {
            RoundKeys::Rk128(rk) => wrapper::encrypt_with_aes128(inout, &rk),
            RoundKeys::Rk192(rk) => wrapper::encrypt_with_aes192(inout, &rk),
            RoundKeys::Rk256(rk) => wrapper::encrypt_with_aes256(inout, &rk),
        }
    }

    fn decrypt_block(&self, inout: &mut AESState) {
        match self.round_keys {
            RoundKeys::Rk128(rk) => wrapper::decrypt_with_aes128(inout, &rk),
            RoundKeys::Rk192(rk) => wrapper::decrypt_with_aes192(inout, &rk),
            RoundKeys::Rk256(rk) => wrapper::decrypt_with_aes256(inout, &rk),
        }
    }
}

enum MasterKey { Mk128(Key128), Mk192(Key192), Mk256(Key256) }

enum RoundKeys { Rk128(RKey128), Rk192(RKey192), Rk256(RKey256) }

type RKey128 = [u8; 16 * 11];
type RKey192 = [u8; 16 * 13];
type RKey256 = [u8; 16 * 15];

impl From<AESMasterKey> for MasterKey {
    fn from(value: AESMasterKey) -> Self {
        match value {
            AESMasterKey::Mk128(v) => MasterKey::Mk128(v),
            AESMasterKey::Mk192(v) => MasterKey::Mk192(v),
            AESMasterKey::Mk256(v) => MasterKey::Mk256(v),
        }
    }
}
mod wrapper {
    use crate::aes::{AESState, MasterKey, RKey128, RKey192, RKey256, RoundKeys};

    pub(super) fn encrypt_with_aes128(inout: &mut AESState, rk: &RKey128) {
        build_aes_wrapper(ffi::enc_with_aes128)(inout, rk)
    }

    pub(super) fn encrypt_with_aes192(inout: &mut AESState, rk: &RKey192) {
        build_aes_wrapper(ffi::enc_with_aes192)(inout, rk)
    }

    pub(super) fn encrypt_with_aes256(inout: &mut AESState, rk: &RKey256) {
        build_aes_wrapper(ffi::enc_with_aes256)(inout, rk)
    }

    pub(super) fn decrypt_with_aes128(inout: &mut AESState, rk: &RKey128) {
        build_aes_wrapper(ffi::dec_with_aes128)(inout, rk)
    }

    pub(super) fn decrypt_with_aes192(inout: &mut AESState, rk: &RKey192) {
        build_aes_wrapper(ffi::dec_with_aes192)(inout, rk)
    }

    pub(super) fn decrypt_with_aes256(inout: &mut AESState, rk: &RKey256) {
        build_aes_wrapper(ffi::dec_with_aes256)(inout, rk)
    }

    pub(super) fn schedule_key(mk: &MasterKey) -> RoundKeys {
        unsafe {
            match mk {
                MasterKey::Mk128(mk) => {
                    let mut round_keys = [0u8; 16 * 11];
                    ffi::schedule_aes128(&ffi::MasterKey { sz128: *mk }, round_keys.as_mut_ptr());
                    RoundKeys::Rk128(round_keys)
                },
                MasterKey::Mk192(mk) => {
                    let mut round_keys = [0u8; 16 * 13];
                    ffi::schedule_aes192(&ffi::MasterKey { sz192: *mk }, round_keys.as_mut_ptr());
                    RoundKeys::Rk192(round_keys)
                },
                MasterKey::Mk256(mk) => {
                    let mut round_keys = [0u8; 16 * 15];
                    ffi::schedule_aes256(&ffi::MasterKey { sz256: *mk }, round_keys.as_mut_ptr());
                    RoundKeys::Rk256(round_keys)
                },
            }
        }
    }

    fn build_aes_wrapper<const R: usize>(
        raw: unsafe extern "C" fn (* const ffi::State, * const ffi::State, * mut ffi::State)
    ) -> impl Fn(&mut AESState, &[u8; R]) {
        move | inout: &mut AESState, rk: &[u8; R] | unsafe {
            let mut temp = ffi::State { bytes: [0u8; 16] };

            raw(&ffi::State { bytes: *inout }, rk.as_ptr().cast(), &mut temp);
            inout.copy_from_slice(&temp.bytes);
        }
    }

    mod ffi {
        #[repr(C)]
        pub(super) union State {
            pub bytes: [u8; 16],
            pub words: [u32; 4],
        }

        #[repr(C)]
        pub(super) union MasterKey {
            pub sz128: [u8; 16],
            pub sz192: [u8; 24],
            pub sz256: [u8; 32],
        }

        unsafe extern "C" {
            pub(super) fn enc_with_aes128(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn enc_with_aes192(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn enc_with_aes256(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn dec_with_aes128(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn dec_with_aes192(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn dec_with_aes256(pt: * const State, rk: * const State, ct: * mut State);
            pub(super) fn schedule_aes128(mk: * const MasterKey, rk: * mut u8);
            pub(super) fn schedule_aes192(mk: * const MasterKey, rk: * mut u8);
            pub(super) fn schedule_aes256(mk: * const MasterKey, rk: * mut u8);
        }
    }
}

