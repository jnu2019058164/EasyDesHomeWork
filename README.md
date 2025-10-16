##  DES加解密工具
###  Get start
- 程序在program目录中，提供Windows版本与macOS版本运行文件
- 输入 -h 输出使用帮助：
```
./home_work1 -h
```

```
A simple DES encryption/decryption tool

Usage: home_work1 [OPTIONS] -i <INPUT> -k <KEY> <COMMAND>

Arguments:
  <COMMAND>  选择加密或解密(choose encrypt or decrypt) [possible values: encrypt, decrypt]

Options:
  -i <INPUT>      输入明文(enter plainetext)
  -k <KEY>        输入密钥(enter key)
  -b              以base64编码显示输出(show output in base64)
  -h, --help      Print help
  -V, --version   Print version
```
- 加密信息，这里使用12345678作为key加密一段信息，结果输出一段乱码：
```
./home_work1 -i "Hello World" -k 12345678 encrypt
```
```
�Rd�\u{7}�ʩ\u{6}��e�\u{73e},
```
- 解密信息，这里同样使用12345678作为key解密刚刚加密的信息，这里使用base64编码来通信：
```
./home_work1 decrypt -i $(./home_work1 -i "Hello World" -k 12345678 encrypt -b) -k 12345678 -b
```
```
Hello World
```
欢迎继续使用

### 编译
- 项目使用rust语言，请确保你的机器安装了rust
- 直接使用cargo  build即可得到可运行程序
```
cargo build --release
```
