
/// The set of characters used for base64 encoding,
const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(bytes: &[u8]) -> String {
    // Base64 encodes every 3 bytes of input into 4 characters of output,
    // so we can calculate the required capacity for the output string in advance to avoid reallocations.
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);

    let mask = 0x3F; // Mask to extract 6 bits (0011 1111)

    for chunk in bytes.chunks(3) {
        let byte0 = chunk[0] as usize;
        let byte1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let byte2 = chunk.get(2).copied().unwrap_or(0) as usize;

        // Combine the three bytes into a single 24-bit number
        let n = (byte0 << 16) | (byte1 << 8) | byte2;

        // Extract the 6-bit segments and map them to the corresponding characters in the CHARSET
        out.push(CHARSET[(n >> 18) as usize] as char);
        out.push(CHARSET[(n >> 12 & mask) as usize] as char);
        out.push(if chunk.len() > 1 {
            CHARSET[(n >> 6 & mask) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            CHARSET[(n & mask) as usize] as char
        } else {
            '='
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn test_encode() {
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"f"), "Zg==");
        assert_eq!(encode(b"fo"), "Zm8=");
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"foob"), "Zm9vYg==");
        assert_eq!(encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    }
}
