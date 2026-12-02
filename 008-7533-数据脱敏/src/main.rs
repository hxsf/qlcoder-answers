use md5::{Digest, Md5};
use hex_literal::hex;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for year in 1960..=1990 {
        for month in 1..=12u8 {
            for day in 1..=31 {
                let date = format!("{}{:02}{:02}", year, month, day);
                let mut hasher = Md5::new();
                hasher.update(date.as_bytes());
                let hash = hasher.finalize();
                if hash.as_slice() == hex!("7E38890B870934B126F66857ED6B57B9") {
                    println!("{}", date);
                    return Ok(())
                }
            }
        }
    }
    Ok(())
}