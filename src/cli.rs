use clap::{Parser, ValueEnum};


// simple cli 4 getting args

#[derive(Parser)]
#[command(name = "DES Tool",author="202534246300_ChenHuihuang", version = "1.0", about = "A simple DES encryption/decryption tool", long_about = None)]
pub struct Cli {
    #[arg(value_enum,help = "选择加密或解密(choose encrypt or decrypt)")]
    pub command: Commands,

    #[arg(short='i', long=None, help = "输入明文(enter plainetext)")]    
    pub input: String,

    #[arg(short='k', long=None, help = "输入密钥(enter key)")]
    pub key: String,

    #[arg(short='b', long=None, help = "以base64编码显示输出(show output in base64)", default_value_t = false)]
    pub base_64: bool,
}

#[derive(ValueEnum, Clone)]
pub enum Commands {
    Encrypt,
    Decrypt
}