# MPC Test

A Rust project for testing fixed-point arithmetic operations and encoding/decoding between fixed-point numbers and finite field elements (BLS12-381). This appears to be a test project for secure multi-party computation (MPC) operations.

## Overview

This project demonstrates:
- Secure multi-party computation (MPC) share reconstruction
- Reading and reconstructing field values from secret shares (3-party setup)
- Fixed-point number conversions (f64 → fixed-point)
- Encoding fixed-point numbers to finite field elements
- Field arithmetic operations (multiplication)
- Truncation of field values with random masking
- Decoding field values back to fixed-point numbers

## Dependencies

- `fixed` - Fixed-point number types
- `ark-ff` - Finite field arithmetic
- `ark-bls12-381` - BLS12-381 curve implementation
- `rand` - Random number generation
- `rand_chacha` - ChaCha20 RNG implementation
- `serde` - Serialization framework for JSON parsing
- `serde_json` - JSON support for serde
- `hex` - Hexadecimal encoding/decoding utilities

## Fixed-Point Types

- **I48F15**: Input fixed-point type (`FixedI64<U15>`) - 48 integer bits, 15 fractional bits (scaling factor: 2^15)
- **I97F30**: Output fixed-point type (`FixedI128<U30>`) - 97 integer bits, 30 fractional bits (scaling factor: 2^30)

## Fixed-Point Encoding/Decoding

The project uses explicit encoding and decoding with proper range checking:

- **Encoding**: Fixed-point numbers are explicitly encoded to field elements using a scaling factor of 2^30 for `I97F30` (or 2^15 for `I48F15`). The scaling factor is built into the fixed-point representation.
- **Decoding**: Field elements are only decoded if they were previously encoded as fixed-point numbers and fit within the valid i128 range. Decoding functions return `Option` types to safely handle values that cannot be decoded.
- **Range Checking**: All decode functions check that field elements fit within the expected integer range (i64 for `I48F15`, i128 for `I97F30`) before attempting to decode.

## Building

```bash
cargo build
```

## Running

```bash
cargo run
```

The program reads secret shares from `shares/party_0.json`, `shares/party_1.json`, and `shares/party_2.json`, reconstructs the original values, and performs computations on them.

## Shares and Secret Sharing

The project implements a **3-party secret sharing scheme** (additive secret sharing) where secret values are split into shares distributed among three parties. Each party holds only a share of the secret, and the original value can only be reconstructed when all parties combine their shares.

### Share Structure

Each party's share file (`party_0.json`, `party_1.json`, `party_2.json`) contains a **matrix structure** with hex-encoded field element shares:

```json
{
  "matrix": [
    [
      { "x": "...", "y": "..." },  // Share at position [0][0]
      { "x": "...", "y": "..." }   // Share at position [0][1]
    ],
    [
      { "x": "...", "y": "..." },  // Share at position [1][0]
      { "x": "...", "y": "..." }   // Share at position [1][1]
    ]
  ]
}
```

- **`x` field**: Coordinate/index value (typically the same across all parties for the same position)
- **`y` field**: The actual secret share (different for each party, even at the same position)

### Secret Sharing Scheme

The project uses **additive secret sharing** over a finite field (BLS12-381 `Fr`):

1. **Sharing**: A secret value `s` is split into shares `s₁, s₂, s₃` such that:
   ```
   s = s₁ + s₂ + s₃  (mod p)
   ```
   where `p` is the field modulus.

2. **Distribution**: Each party `i` receives share `sᵢ`. No single party can reconstruct the secret alone.

3. **Reconstruction**: The secret is recovered by summing all shares:
   ```rust
   let secret = share_0 + share_1 + share_2;
   ```

### Code Implementation

The reconstruction process works as follows:

```rust
// Read shares from all parties
let shares_0 = read_shares("shares/party_0.json");
let shares_1 = read_shares("shares/party_1.json");
let shares_2 = read_shares("shares/party_2.json");

// Reconstruct first secret value by summing shares from position [0][0]
let fv_data_1 = reconstruct_from_shares(&[
    &shares_0.matrix[0][0].y,  // Share from party 0 at position [0][0]
    &shares_1.matrix[0][0].y,  // Share from party 1 at position [0][0]
    &shares_2.matrix[0][0].y,  // Share from party 2 at position [0][0]
]);

// Reconstruct second secret value by summing shares from position [1][0]
let fv_data_2 = reconstruct_from_shares(&[
    &shares_0.matrix[1][0].y,  // Share from party 0 at position [1][0]
    &shares_1.matrix[1][0].y,  // Share from party 1 at position [1][0]
    &shares_2.matrix[1][0].y,  // Share from party 2 at position [1][0]
]);
```

The `reconstruct_from_shares()` function:
1. Parses hex-encoded share strings from each party
2. Converts them to field elements (`Fr`) using `Fr::from_be_bytes_mod_order()`
3. Sums all shares to reconstruct the original secret value

**Example**: If the matrix stores shares for two secret values:
- Secret 1 shares are at `matrix[0][0].y` across all parties
- Secret 2 shares are at `matrix[1][0].y` across all parties
- Each secret is independently reconstructed by summing its corresponding shares

### Security Properties

- **Privacy**: No single party can learn the secret value from their share alone
- **Correctness**: All parties together can reconstruct the exact original value
- **MPC Compatibility**: This additive sharing scheme is compatible with secure multi-party computation protocols (e.g., SPDZ, Protocol 17) where arithmetic operations can be performed directly on shares without reconstructing the secret

## Features

### Core Encoding/Decoding Functions

- `encode_fixed<F: PrimeField>(x: f64) -> F` - **Recommended**: Encode f64 to field element using explicit scaling factor 2^30. Converts f64 → `FixedI128<U30>` → field element.
- `decode_fixed<F: PrimeField>(x: F) -> Option<I97F30>` - **Recommended**: Safely decode field elements back to `FixedI128<U30>` with range checking. Returns `None` if the value cannot be decoded.

### Legacy Functions (for compatibility)

- `to_fixed()` - Convert f64 to `I48F15` fixed-point representation
- `encode_to_field()` - Encode `I48F15` fixed-point numbers to finite field elements (Fr) using scaling factor 2^15
- `decode_from_field()` - Decode field elements back to `I97F30` fixed-point numbers (now returns `Option`)
- `truncated_decode_from_field()` - Decode field elements to `I48F15` fixed-point format (now returns `Option`)

### MPC Operations

- `read_shares()` - Read and parse share data from JSON files
- `reconstruct_from_shares()` - Reconstruct field values by summing shares from multiple parties
- `multiply_fp()` - Multiply two fixed-point numbers
- `multiply_fv()` - Multiply two field-encoded values
- `truncate_field_value()` - Truncate field values using random masking (Protocol 17 / SPDZ style, compatible with MPC truncation)

## Notes

- **Encoding Safety**: Fixed-point values are explicitly encoded before being converted to field elements. Decoding is only performed on values that were previously encoded, preventing warnings about decoding arbitrary field elements.
- **Range Checking**: All decode functions include range checks to ensure field elements fit within the expected integer range before decoding. Values that exceed the range return `None` instead of causing panics or producing incorrect results.
- **MPC Compatibility**: The encoding/decoding implementation is compatible with MPC truncation logic (Protocol 17 / SPDZ style). The truncation protocol ensures values remain in a manageable range after arithmetic operations.
- **Truncation**: The truncation function uses a deterministic RNG with a seed for testing purposes. In production, use a secure random number generator.
- **K Value**: K value for Cochrane-Armitage test is set to 40
- **Truncation Mask**: The truncation mask uses `b + K` bits where `b` is the number of bits to represent a signed real number

