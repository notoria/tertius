#![no_std]

#[derive(Debug, Clone, Copy)]
pub enum GeneralCategory {
    Lu = 0o10, // Lu = 0b000_000,
    Ll = 0o11, // Ll = 0b000_001,
    Lt = 0o12, // Lt = 0b000_010,
    Lm = 0o13, // Lm = 0b000_011,
    Lo = 0o14, // Lo = 0b000_100,
    Mn = 0o20, // Mn = 0b001_000,
    Mc = 0o21, // Mc = 0b001_001,
    Me = 0o22, // Me = 0b001_010,
    Nd = 0o30, // Nd = 0b010_000,
    Nl = 0o31, // Nl = 0b010_001,
    No = 0o32, // No = 0b010_010,
    Pc = 0o40, // Pc = 0b011_000,
    Pd = 0o41, // Pd = 0b011_001,
    Ps = 0o42, // Ps = 0b011_010,
    Pe = 0o43, // Pe = 0b011_011,
    Pi = 0o44, // Pi = 0b011_100,
    Pf = 0o45, // Pf = 0b011_101,
    Po = 0o46, // Po = 0b011_110,
    Sm = 0o50, // Sm = 0b100_000,
    Sc = 0o51, // Sc = 0b100_001,
    Sk = 0o52, // Sk = 0b100_010,
    So = 0o53, // So = 0b100_011,
    Zs = 0o60, // Zs = 0b101_000,
    Zl = 0o61, // Zl = 0b101_001,
    Zp = 0o62, // Zp = 0b101_010,
    Cc = 0o70, // Cc = 0b110_000,
    Cf = 0o71, // Cf = 0b110_001,
    Cs = 0o72, // Cs = 0b110_010,
    Co = 0o73, // Co = 0b110_011,
    Cn = 0o74, // Cn = 0b110_100,
}

include!(concat!(env!("OUT_DIR"), "/unicode_data.rs"));
