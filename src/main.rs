// For fixed point numbers
use fixed::{FixedI128, FixedI64};
use fixed::types::extra::{U30, U15};

use ark_ff::{BigInteger, FpParameters, PrimeField, Field};

// for encoding to field value
use ark_bls12_381::Fr;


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

fn main() {
    println!("This is a test project!");

    // Original data in f64, should come to about 4
    let f64_data_1: f64 = 1.99996;
    let f64_data_2: f64 = 1.99996;
    println!("original: {} | {}", f64_data_1, f64_data_2);
    println!();
    
    // Convert to Fixed point
    let fp_data_1: I48F15 = to_fixed(f64_data_1);
    let fp_data_2: I48F15 = to_fixed(f64_data_2);
    println!("fixed points: {} | {}", fp_data_1, fp_data_2);
    println!();


    // Multiply the fixed point numbers
    let fp_product: I97F30 = multiply_fp(fp_data_1, fp_data_2);
    println!("fixed point product: {}", fp_product);
    println!();

    // Encode the fixed point values to field values
    let fv_data_1: Fr = encode_to_field(fp_data_1);
    let fv_data_2: Fr = encode_to_field(fp_data_2);
    println!("field values: {} | {}", fv_data_1, fv_data_2);
    println!();

    // Multiply the field values
    let fv_product: Fr = multiply_fv(fv_data_1, fv_data_2);
    println!("field value product: {}", fv_product);
    println!();

    // For now decode the field value product
    let fv_to_fp_product: I97F30 = decode_from_field(fv_product);
    println!("field value to fixed point product: {}", fv_to_fp_product);
    println!();

    // Actually: truncate the field value before decoding b = k + f and s = f 
    // (k = 48(number of bits to represent a signed real number),f = 15(number of fractional bits))
    // b = 63 and s = 15
    let fv_product_truncated: Fr = truncate_field_value(fv_product, 63, 15);
    println!("truncated field value: {}", fv_product_truncated);
    println!();

    // Decode the truncated field value
    let truncated_fv_to_fp: I97F30 = decode_from_field(fv_product_truncated);
    println!("truncated field value to fixed point: {}", truncated_fv_to_fp);
    println!();

}

// convert a float to a fixed point number with integer 97 and decimal 30
pub fn to_fixed(num: f64) -> I48F15 {
    let result = I48F15::from_num(num);
    result
}

// We need to encode all real numbers into our finite field representation for field arithmetic
pub fn encode_to_field(x: I48F15) -> Fr {
    let scaled: i64 = x.to_bits();
    let bytes = scaled.to_be_bytes();
    Fr::from_be_bytes_mod_order(&bytes)
}

// Decode from field value to i128 and convert to I97F30
pub fn truncated_decode_from_field(fv: Fr) -> I48F15 {
    let bytes = fv.into_repr().to_bytes_be();
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[bytes.len()-16..]);
    let bits = i64::from_be_bytes(arr);

    let num = I48F15::from_bits(bits);
    num
}

// Decode from field value to i128 and convert to I97F30
pub fn decode_from_field(fv: Fr) -> I97F30 {
    let bytes = fv.into_repr().to_bytes_be();
    let mut arr = [0u8; 16];
    arr.copy_from_slice(&bytes[bytes.len()-16..]);
    let bits = i128::from_be_bytes(arr);

    let num = I97F30::from_bits(bits);
    num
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
    let two_s_inv = two_s.inverse().expect("2^s should have an inverse in Fr");
    
    // Calculate the truncated result
    println!("fv + r_tail - xr_tail: {}", fv + r_tail - xr_tail);
    // let result = two_s_inv * (fv + r_tail - xr_tail);
    // Remove inverse for now since it's  the answer up for some reason (probably because we aren't getting shares from other parties yet)
    let result = (fv + r_tail - xr_tail);
    
    result
}

// goksualc