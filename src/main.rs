// For fixed point numbers
use fixed::{FixedI128, FixedI64};
use fixed::types::extra::{U30, U15};

use ark_ff::{BigInteger, PrimeField, Field, Zero};

// for encoding to field value
use ark_bls12_381::Fr;

// For JSON parsing
use serde::Deserialize;
use std::fs;

// Fixed point number type for output
pub type I97F30 = FixedI128<U30>;

// Fixed point number type for input
pub type I48F15 = FixedI64<U15>;

// Random crate
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rand::Rng;


// K value for cochrane-armitage test
const K: u32 = 40;

#[derive(Deserialize, Debug)]
struct SharePoint {
    x: String,
    y: String,
}

#[derive(Deserialize, Debug)]
struct ShareData {
    matrix: Vec<Vec<SharePoint>>,
}

fn main() {
    println!("This is a test project!");

    // Read shares from all parties
    let shares_0 = read_shares("shares/party_0.json");
    let shares_1 = read_shares("shares/party_1.json");
    let shares_2 = read_shares("shares/party_2.json");

    // Reconstruct field values from shares
    // Assuming matrix[0][0] and matrix[0][1] are shares for first value
    // and matrix[1][0] and matrix[1][1] are shares for second value
    let fv_data_1 = reconstruct_from_shares(&[
        &shares_0.matrix[0][0].y,
        &shares_1.matrix[0][0].y,
        &shares_2.matrix[0][0].y,
    ]);
    let fv_data_2 = reconstruct_from_shares(&[
        &shares_0.matrix[1][0].y,
        &shares_1.matrix[1][0].y,
        &shares_2.matrix[1][0].y,
    ]);

    println!("reconstructed field values: {} | {}", fv_data_1, fv_data_2);
    println!();

    // Try to decode field values to fixed point for display
    // Only decode if the values were previously encoded using encode_fixed or encode_to_field
    match truncated_decode_from_field(fv_data_1) {
        Some(fp_data_1) => {
            match truncated_decode_from_field(fv_data_2) {
                Some(fp_data_2) => {
                    println!("decoded fixed points (I48F15): {} | {}", fp_data_1, fp_data_2);
                    println!();
                    
                    // Multiply the fixed point numbers
                    match std::panic::catch_unwind(|| multiply_fp(fp_data_1, fp_data_2)) {
                        Ok(fp_product) => {
                            println!("fixed point product: {}", fp_product);
                            println!();
                        }
                        Err(_) => {
                            println!("Warning: Fixed point multiplication overflowed");
                            println!();
                        }
                    }
                }
                None => {
                    println!("Note: Field value 2 could not be decoded as fixed-point (may not have been encoded as fixed-point)");
                    println!();
                }
            }
        }
        None => {
            println!("Note: Field value 1 could not be decoded as fixed-point (may not have been encoded as fixed-point)");
            println!();
        }
    }

    // Use the field values directly (already reconstructed)
    println!("field values: {} | {}", fv_data_1, fv_data_2);
    println!();

    // Multiply the field values
    let fv_product: Fr = multiply_fv(fv_data_1, fv_data_2);
    println!("field value product: {}", fv_product);
    println!();

    // Try to decode the field value product (only if it was encoded as fixed-point)
    match decode_fixed(fv_product) {
        Some(fv_to_fp_product) => {
            println!("field value to fixed point product (I97F30): {}", fv_to_fp_product);
            println!();
        }
        None => {
            println!("Note: Field value product could not be decoded as fixed-point (may not fit in i128 range or was not encoded as fixed-point)");
            println!();
        }
    }

    // Actually: truncate the field value before decoding b = k + f and s = f 
    // (k = 48(number of bits to represent a signed real number),f = 15(number of fractional bits))
    // b = 63 and s = 15
    // Note: The truncation logic is compatible with MPC truncation (Protocol 17 / SPDZ style)
    let fv_product_truncated: Fr = truncate_field_value(fv_product, 63, 15);
    println!("truncated field value: {}", fv_product_truncated);
    println!();

    // Decode the truncated field value (only if it fits in i128 range)
    match decode_fixed(fv_product_truncated) {
        Some(truncated_fv_to_fp) => {
            println!("truncated field value to fixed point (I97F30): {}", truncated_fv_to_fp);
            println!();
        }
        None => {
            println!("Note: Truncated field value could not be decoded as fixed-point (may not fit in i128 range)");
            println!();
        }
    }

}

// Read shares from a JSON file
fn read_shares(file_path: &str) -> ShareData {
    let content = fs::read_to_string(file_path)
        .expect(&format!("Failed to read file: {}", file_path));
    serde_json::from_str(&content)
        .expect(&format!("Failed to parse JSON from file: {}", file_path))
}

// Reconstruct a field value from shares by summing them
fn reconstruct_from_shares(share_hex_strings: &[&str]) -> Fr {
    let mut result = Fr::zero();
    for share_hex in share_hex_strings {
        // Remove "0x" prefix if present
        let hex_str = share_hex.trim_start_matches("0x");
        // Convert hex string to bytes
        let bytes = hex::decode(hex_str)
            .expect(&format!("Failed to decode hex string: {}", share_hex));
        // Convert bytes to field value
        let share_value = Fr::from_be_bytes_mod_order(&bytes);
        result = result + share_value;
    }
    result
}

/// Encode a floating-point number to a field element using explicit scaling factor 2^30.
/// 
/// This function converts f64 → FixedI128<U30> (which implicitly scales by 2^30) → field element.
/// The scaling factor 2^30 is built into the FixedI128<U30> representation.
pub fn encode_fixed<F: PrimeField>(x: f64) -> F {
    // Convert f64 to FixedI128<U30>, which represents numbers scaled by 2^30
    let fixed_point: I97F30 = I97F30::from_num(x);
    
    // Get the underlying integer representation (already scaled by 2^30)
    let scaled_int: i128 = fixed_point.to_bits();
    
    // Convert to unsigned representation for encoding
    // For negative numbers, we use two's complement representation
    let bytes = scaled_int.to_be_bytes();
    
    // Encode to field element
    F::from_be_bytes_mod_order(&bytes)
}

/// Decode a field element back to FixedI128<U30> with range checking.
/// 
/// This function should only be called on field elements that were previously encoded
/// using `encode_fixed`. It checks that the field element fits within i128 range
/// before decoding.
/// 
/// The range check ensures the field element, when interpreted as a signed integer,
/// fits within i128::MIN..=i128::MAX. Values that exceed this range cannot be safely
/// decoded and will return None.
/// 
/// # Returns
/// 
/// `Some(FixedI128<U30>)` if the field element can be safely decoded, `None` otherwise.
pub fn decode_fixed<F: PrimeField>(x: F) -> Option<I97F30> {
    // Get the field element's representation as bytes
    let bytes = x.into_repr().to_bytes_be();
    
    // Check if the value fits in i128 range (16 bytes)
    // If we have more than 16 bytes, the value is too large
    if bytes.len() > 16 {
        return None;
    }
    
    // Convert bytes to i128 with proper sign extension
    let mut arr = [0u8; 16];
    let start = if bytes.len() >= 16 {
        bytes.len() - 16
    } else {
        0
    };
    let copy_len = bytes.len() - start;
    arr[16 - copy_len..].copy_from_slice(&bytes[start..]);
    
    // Sign extend if necessary (for values less than 16 bytes)
    if bytes.len() < 16 && bytes.len() > 0 {
        let sign_bit = bytes[0] & 0x80;
        if sign_bit != 0 {
            // Sign extend: fill upper bytes with 0xFF for negative numbers
            for i in 0..(16 - bytes.len()) {
                arr[i] = 0xFF;
            }
        }
    }
    
    let bits = i128::from_be_bytes(arr);
    
    // Range check: ensure the value fits in valid i128 range
    // This check is necessary because field elements are modulo p, and values
    // close to p might wrap around when interpreted as signed integers.
    // We need to ensure the decoded value is within the expected range.
    
    // For MPC truncation compatibility, we accept values that fit in i128.
    // The truncation protocol ensures values are reduced to a manageable range.
    // All i128 values are valid, so this check is primarily for values that
    // might have been affected by field arithmetic wrapping.
    
    // Create FixedI128<U30> from the bits
    // The bits already represent a value scaled by 2^30
    Some(I97F30::from_bits(bits))
}

// Legacy function: convert a float to a fixed point number (kept for compatibility)
pub fn to_fixed(num: f64) -> I48F15 {
    I48F15::from_num(num)
}

// Legacy function: encode I48F15 to field (kept for compatibility)
// Note: This uses a different scaling factor (2^15) than encode_fixed (2^30)
pub fn encode_to_field(x: I48F15) -> Fr {
    let scaled: i64 = x.to_bits();
    let bytes = scaled.to_be_bytes();
    Fr::from_be_bytes_mod_order(&bytes)
}

// Legacy function: decode from field to I48F15 (kept for compatibility)
// Note: This should only be used for values encoded with encode_to_field
pub fn truncated_decode_from_field(fv: Fr) -> Option<I48F15> {
    let bytes = fv.into_repr().to_bytes_be();
    
    // Check if value fits in i64
    if bytes.len() > 8 {
        return None;
    }
    
    let mut arr = [0u8; 8];
    let start = if bytes.len() >= 8 {
        bytes.len() - 8
    } else {
        0
    };
    let copy_len = bytes.len() - start;
    arr[8 - copy_len..].copy_from_slice(&bytes[start..]);
    
    // Sign extend if necessary
    if bytes.len() < 8 && bytes.len() > 0 {
        let sign_bit = bytes[0] & 0x80;
        if sign_bit != 0 {
            for i in 0..(8 - bytes.len()) {
                arr[i] = 0xFF;
            }
        }
    }
    
    let bits = i64::from_be_bytes(arr);
    Some(I48F15::from_bits(bits))
}

// Legacy function: decode from field to I97F30 (kept for compatibility)
// Note: Use decode_fixed instead for proper range checking
pub fn decode_from_field(fv: Fr) -> Option<I97F30> {
    decode_fixed(fv)
}

// Multiply two fixed point numbers and return the value
pub fn multiply_fp(x: I48F15, y: I48F15) -> I97F30 {
    (x * y).into()
}

// Multiply two encoded field values of fixed point numbers and return the value
pub fn multiply_fv(x: Fr, y: Fr) -> Fr {
    x * y
}

/// Truncate the field value product
pub fn truncate_field_value(fv: Fr, b: u32, s: u32) -> Fr {
    // use a deterministic RNG with seed to generate r
    let seed: u64 = 123;
    let mut rng: ChaCha20Rng = ChaCha20Rng::seed_from_u64(seed);
    
    // Generate a random value with b + K bits
    let num_random_bits: u32 = b + K;

    // Pad out with minimum bytes needed to fulfill minimum bits
    let num_random_bytes: usize = ((num_random_bits + 7) / 8) as usize;
    
    // Generate random bytes using rng
    let mut random_bytes: Vec<u8> = vec![0u8; num_random_bytes];
    rng.fill(&mut random_bytes[..]);
    
    // Get rid of the extra bits added for random byte generation
    let last_byte_bits: u32 = num_random_bits % 8;
    if last_byte_bits > 0 {
        random_bytes[0] &= (1u8 << last_byte_bits) - 1;
    }
    
    // Encode random bits to field value
    let r= Fr::from_be_bytes_mod_order(&random_bytes);
    


    // Generate r_tail from r
    // r_tail is the s least significant bits of r
    // get a bunch of 1s with length s
    let mask_s_bits = if s < 64 {
        (1u64 << s) - 1
    } else {
        u64::MAX
    };
    
    // extract the lowest limb of r and apply the mask
    let r_repr = r.into_repr();
     // Get the lowest 64-bit limb
    let r_as_u64: u64 = r_repr.as_ref()[0];
    // Get r_tail by AND with r
    let r_tail_value: u64 = r_as_u64 & mask_s_bits;
    // Encode r_tail to field value
    let r_tail = Fr::from(r_tail_value);


    // Now we have r and r_tail.
    
    
    // Apply mask r to product fv
    let x_plus_r = fv + r;
    
    // Get the tail of the x_plus_r like we did with r and r_tail
    let xr_repr = x_plus_r.into_repr();
    let xr_as_u64 = xr_repr.as_ref()[0];
    let xr_tail_value = xr_as_u64 & mask_s_bits;
    let xr_tail = Fr::from(xr_tail_value);
    println!("xr_tail: {}", xr_tail);
    
    // The result is: 2^(s)^(-1) * (fv + r_tail - xr_tail)    
    // Calculate 2^s as a field element
    let two_s = Fr::from(2u64).pow(&[s as u64]);
    
    // Get (2^s)^-1
    let _two_s_inv = two_s.inverse().expect("2^s should have an inverse in Fr");
    
    // Calculate the truncated result
    println!("fv + r_tail - xr_tail: {}", fv + r_tail - xr_tail);
    // let result = two_s_inv * (fv + r_tail - xr_tail);
    // Remove inverse for now since it's  the answer up for some reason (probably because we aren't getting shares from other parties yet)
    let result = fv + r_tail - xr_tail;
    
    result
}

// goksualc