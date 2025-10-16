use home_work1::{cli, des_crypto::{self, DesBlockCipher}};
// use home_work1::des_crypto;
use clap::Parser;

fn main() {
    let args = cli::Cli::parse();
    match args.command {
        // 加密
        cli::Commands::Encrypt => {
            // 判定key长度
            if args.key.len() != 8 {
                eprintln!("不接受不满8字节的Key（key must be 8 bytes）");
                return;
            }
            // 构建加密数据结构
            let des_data = des_crypto::DesData {
                key: args.key.as_bytes().try_into().expect("Key must be 8 bytes"),
                text: args.input,
            };
            // 判定是否使用base64输出
            if args.base_64 {
                let encrypted_base64 = des_data.encrypt_base64();
                println!("{}", encrypted_base64);
                return;
            }else {
                let encrypted = des_data.encrypt();
                println!("{:?}", String::from_utf8_lossy(&encrypted));
            }
        }

        // 解密
        cli::Commands::Decrypt => {
            // 判定key长度
            if args.key.len() != 8 {
                eprintln!("不接受不满8字节的Key（key must be 8 bytes）");
                return;
            }
            // 构建解密数据结构
            let des_data = des_crypto::DesData {
                key: args.key.as_bytes().try_into().expect("Key must be 8 bytes"),
                text: args.input,
            };
            // 判定是否使用base64输入
            if args.base_64 {
                let decrypted_base64 = des_data.decrypt_base64();
                println!("{}", decrypted_base64);
                return;
            }
            else{
                let decrypted = des_data.decrypt();
                println!("{:?}", String::from_utf8_lossy(&decrypted));
                return;
            }
        }
    }
    

    // des_crypto::test();
}
