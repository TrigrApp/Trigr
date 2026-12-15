use minisign::{KeyAlgorithm, KeyPair, SecretKeyBox};
use std::fs;
use std::io::Cursor;

fn read(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn write(path: &str, data: &[u8]) {
    fs::write(path, data).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str).unwrap_or("") {
        "generate" => {
            let sec = args.get(2).expect("usage: generate <sec_key_path> <pub_key_path>");
            let pubk = args.get(3).expect("usage: generate <sec_key_path> <pub_key_path>");
            let kp =
                KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).expect("keygen");
            let sk_box = kp
                .sk
                .to_box(Some("trigr release private key"))
                .expect("sk box");
            write(sec, sk_box.into_string().as_bytes());
            write(
                pubk,
                format!(
                    "untrusted comment: trigr release key\n{}\n",
                    kp.pk.to_base64()
                )
                .as_bytes(),
            );
            println!("keypair written");
        }
        "sign" => {
            let sec = args.get(2).expect("usage: sign <sec_key_path> <file> <sig_path>");
            let file = args.get(3).expect("usage: sign <sec_key_path> <file> <sig_path>");
            let sig = args.get(4).expect("usage: sign <sec_key_path> <file> <sig_path>");
            let data = read(file);
            let sk_text = String::from_utf8(read(sec)).expect("secret key is text");
            let sk = SecretKeyBox::from_string(&sk_text)
                .unwrap_or_else(|e| panic!("bad secret key: {e}"))
                .into_unencrypted_secret_key()
                .expect("secret key decode");
            let signature = minisign::sign(None, &sk, Cursor::new(&data), None, None)
                .expect("sign");
            write(sig, signature.into_string().as_bytes());
        }
        "verify" => {
            let pubk = args.get(2).expect("usage: verify <pub_key_path> <file> <sig_path>");
            let file = args.get(3).expect("usage: verify <pub_key_path> <file> <sig_path>");
            let sig = args.get(4).expect("usage: verify <pub_key_path> <file> <sig_path>");
            let data = read(file);
            let sig_text = String::from_utf8(read(sig)).expect("signature is text");
            let pk_text = String::from_utf8(read(pubk)).expect("public key is text");
            let pk = minisign::PublicKeyBox::from_string(&pk_text)
                .unwrap_or_else(|e| panic!("bad public key: {e}"))
                .into_public_key()
                .expect("public key decode");
            let sig_box = minisign::SignatureBox::from_string(&sig_text)
                .unwrap_or_else(|e| panic!("bad signature: {e}"));
            let mut reader = Cursor::new(&data);
            minisign::verify(&pk, &sig_box, &mut reader, true, false, true)
                .unwrap_or_else(|e| panic!("verification FAILED: {e}"));
        }
        other => panic!("unknown command {other:?}; use generate|sign|verify"),
    }
}
