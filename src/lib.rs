const C1: u64 = 0x9e37_79b9_7f4a_7c15;
const C2: u64 = 0xbf58_476d_1ce4_e5b9;
const C3: u64 = 0x94d0_49bb_1331_11eb;

pub fn mix(state: u64) -> u64 {
    let mut z: u64 = C1.wrapping_add(state);
    z = (z ^ (z >> 30)).wrapping_mul(C2);
    z = (z ^ (z >> 27)).wrapping_mul(C3);
    z ^ (z >> 31)
}

pub fn mix32(state: u32) -> u64 {
    mix(state.into())
}

pub fn mix16(state: u16) -> u64 {
    mix(state.into())
}

pub fn mix8(state: u8) -> u64 {
    mix(state.into())
}

pub fn mix128(state: u128) -> u64 {
    let lo: u128 = state & 0xffff_ffff_ffff_ffff;
    let hi: u128 = state >> 64;
    let l: u64 = lo as u64;
    let h: u64 = hi as u64;
    mix(l ^ h.rotate_left(32))
}
