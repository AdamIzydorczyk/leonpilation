//! SHA-256 (FIPS 180-4), written by hand like the format readers: the
//! vendored-input record (`extract`) and the provenance pins
//! (`docs/provenance.md`) speak in SHA-256 hex, and a hashing
//! dependency for one CLI subcommand would weigh more than the
//! sixty-odd lines here. One-shot over bytes — the inputs are whole
//! files read once anyway.

/// The 32-byte digest of `data`.
pub fn digest(data: &[u8]) -> [u8; 32] {
    // The round constants of FIPS 180-4, named by what they are.
    const ROUND_CONSTANTS: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];

    // Padding: the message, a 1 bit, zeros, then the 64-bit big-endian
    // bit length — whole 64-byte blocks.
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut block = [0u8; 64];
    let full = data.len() / 64;
    for block_index in 0..full {
        block.copy_from_slice(&data[block_index * 64..block_index * 64 + 64]);
        compress(&mut state, &block, &ROUND_CONSTANTS);
    }
    let tail: &[u8] = &data[full * 64..];
    block[..tail.len()].copy_from_slice(tail);
    block[tail.len()..].fill(0);
    block[tail.len()] = 0x80;
    if tail.len() >= 56 {
        compress(&mut state, &block, &ROUND_CONSTANTS);
        block = [0u8; 64];
    }
    block[56..].copy_from_slice(&bit_len.to_be_bytes());
    compress(&mut state, &block, &ROUND_CONSTANTS);

    let mut out = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Lowercase hex, the form `docs/provenance.md` and `MANIFEST.ron` carry.
pub fn hex(data: &[u8]) -> String {
    digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The compression of FIPS 180-4, in the spec's own shape: `schedule` is
/// its W, `small_sigma_*` its σ0/σ1, `big_sigma_*` its Σ0/Σ1, `choice`
/// and `majority` its Ch and Maj, `temp_*` its T1/T2, and the eight
/// working words it names a…h are `word_0..word_7` in the state's order.
fn compress(state: &mut [u32; 8], block: &[u8; 64], round_constants: &[u32; 64]) {
    let mut schedule = [0u32; 64];
    for (slot, chunk) in schedule.iter_mut().take(16).zip(block.as_chunks::<4>().0) {
        *slot = u32::from_be_bytes(*chunk);
    }
    for index in 16..64 {
        let small_sigma_0 =
            schedule[index - 15].rotate_right(7) ^ schedule[index - 15].rotate_right(18) ^ (schedule[index - 15] >> 3);
        let small_sigma_1 =
            schedule[index - 2].rotate_right(17) ^ schedule[index - 2].rotate_right(19) ^ (schedule[index - 2] >> 10);
        schedule[index] = schedule[index - 16]
            .wrapping_add(small_sigma_0)
            .wrapping_add(schedule[index - 7])
            .wrapping_add(small_sigma_1);
    }
    let [mut word_0, mut word_1, mut word_2, mut word_3, mut word_4, mut word_5, mut word_6, mut word_7] = *state;
    for round in 0..64 {
        let big_sigma_1 = word_4.rotate_right(6) ^ word_4.rotate_right(11) ^ word_4.rotate_right(25);
        let choice = (word_4 & word_5) ^ ((!word_4) & word_6);
        let temp_1 = word_7
            .wrapping_add(big_sigma_1)
            .wrapping_add(choice)
            .wrapping_add(round_constants[round])
            .wrapping_add(schedule[round]);
        let big_sigma_0 = word_0.rotate_right(2) ^ word_0.rotate_right(13) ^ word_0.rotate_right(22);
        let majority = (word_0 & word_1) ^ (word_0 & word_2) ^ (word_1 & word_2);
        let temp_2 = big_sigma_0.wrapping_add(majority);
        word_7 = word_6;
        word_6 = word_5;
        word_5 = word_4;
        word_4 = word_3.wrapping_add(temp_1);
        word_3 = word_2;
        word_2 = word_1;
        word_1 = word_0;
        word_0 = temp_1.wrapping_add(temp_2);
    }
    state[0] = state[0].wrapping_add(word_0);
    state[1] = state[1].wrapping_add(word_1);
    state[2] = state[2].wrapping_add(word_2);
    state[3] = state[3].wrapping_add(word_3);
    state[4] = state[4].wrapping_add(word_4);
    state[5] = state[5].wrapping_add(word_5);
    state[6] = state[6].wrapping_add(word_6);
    state[7] = state[7].wrapping_add(word_7);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The FIPS 180-4 worked examples. A hand-written hash is only as
    /// good as its known answers.
    #[test]
    fn the_fips_examples_hash_as_published() {
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    /// The padding crosses a block boundary at 56 bytes (the length
    /// field no longer fits in the last block) and at 64. These digests
    /// are measured against an independent SHA-256 implementation (the
    /// system python's hashlib, 2026-12-01) — the two padding paths,
    /// pinned.
    #[test]
    fn the_padding_paths_match_at_every_block_boundary() {
        let at = |length: usize| hex(&vec![b'a'; length]);
        assert_eq!(at(55), "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318");
        assert_eq!(at(56), "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a");
        assert_eq!(at(57), "f13b2d724659eb3bf47f2dd6af1accc87b81f09f59f2b75e5c0bed6589dfe8c6");
        assert_eq!(at(64), "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb");
        // Distinct at every length across both paths: a padding bug
        // cannot hide by making two lengths agree.
        let mut seen = std::collections::HashSet::new();
        for length in [54usize, 55, 56, 57, 62, 63, 64, 65, 66, 119, 120, 127, 128, 129] {
            assert!(seen.insert(at(length)), "digest collision at {length} bytes");
        }
    }
}
