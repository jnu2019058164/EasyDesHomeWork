// use std::slice;

// use clap::builder::Str;
use des::cipher::{block_padding::Iso7816, BlockDecryptMut, BlockEncryptMut, KeyInit};

type DesEcbEnc = ecb::Encryptor<des::Des>;
type DesEcbDec = ecb::Decryptor<des::Des>;

use base64::{engine::general_purpose, Engine as _};

// DES data structure
// DES 数据结构
pub struct DesData{
    pub key: [u8;8],
    pub text: String,
}

pub trait DesBlockCipher {
    fn encrypt(&self) -> Vec<u8>;
    fn decrypt(&self) -> Vec<u8>;
    fn encrypt_base64(&self) -> String;
    fn decrypt_base64(&self) -> String;
}

// implement desBlockCipher trait for DesData
// 为 DesData 实现 desBlockCipher trait
impl DesBlockCipher for DesData {
    // des encrypt function
    // des 加密
    fn encrypt(&self) -> Vec<u8> {
        let mut buf = [0u8; 16];
        let pt_len = self.text.len();
        let _pt = self.text.as_bytes();
        buf[..pt_len].copy_from_slice(&_pt);
        let _ct = DesEcbEnc::new(&self.key.into())
            .encrypt_padded_b2b_mut::<Iso7816>(&_pt,&mut buf)
            .unwrap();
        
        return _ct.to_vec();
    }

    // des encrypt and encode to base64
    // des 加密并编码为 base64
    fn encrypt_base64(&self) -> String {
        let mut buf = [0u8; 16];
        let pt_len = self.text.len();
        let _pt = self.text.as_bytes();
        buf[..pt_len].copy_from_slice(&_pt);
        let _ct = DesEcbEnc::new(&self.key.into())
            .encrypt_padded_b2b_mut::<Iso7816>(&_pt,&mut buf)
            .unwrap();
        return general_purpose::STANDARD.encode(_ct);
    }

    // des decrypt function
    // des 解密
    fn decrypt(&self) -> Vec<u8> {
        let mut buf = [0u8; 16];
        let _ct = self.text.as_bytes();
        let _pt = DesEcbDec::new(&self.key.into())
            .decrypt_padded_b2b_mut::<Iso7816>(&_ct, &mut buf)
            .unwrap();

        return _pt.to_vec();
    }

    // des decrypt with base64
    // des 解密 + base64
    fn decrypt_base64(&self) -> String {
        let mut buf = [0u8; 16];
        let _ct = general_purpose::STANDARD.decode(&self.text).unwrap();
        let _pt = DesEcbDec::new(&self.key.into())
            .decrypt_padded_b2b_mut::<Iso7816>(&_ct, &mut buf)
            .unwrap();
        return String::from_utf8_lossy(_pt).to_string();
    }

    
}


// test
pub fn test() {
    let des_data = DesData {
        key: *b"12345678",
        text: "hello".to_string(),
    };
    let encrypted = des_data.encrypt();
    println!("DES Encrypt: \n{:?}", String::from_utf8_lossy(&encrypted));

    let encoded = general_purpose::STANDARD.encode(&encrypted);

    println!("Base64 Encoded: \n{:?}", encoded);

    
    let des_data_t = DesData{
        key: *b"12345678",
        text: general_purpose::STANDARD.decode(&encoded).unwrap().iter().map(|&c| c as char).collect(),
    };

    println!("DES Decrypt: \n{:?}", String::from_utf8_lossy(&des_data_t.decrypt()));
}
