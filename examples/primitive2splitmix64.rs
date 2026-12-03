use std::io;
use std::process::ExitCode;

enum Mode {
    Octet,
    Word,
    Dword,
    Qword,
    Dqword,
}

impl std::str::FromStr for Mode {
    type Err = io::Error;
    fn from_str(s: &str) -> Result<Self, io::Error> {
        match s {
            "8" | "octet" | "Octet" => Ok(Self::Octet),
            "16" | "word" | "Word" => Ok(Self::Word),
            "32" | "dword" | "Dword" => Ok(Self::Dword),
            "64" | "qword" | "Qword" => Ok(Self::Qword),
            "128" | "dqword" | "Dqword" => Ok(Self::Dqword),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid mode: {s}"),
            )),
        }
    }
}

fn io_envkey2val(key: &'static str) -> impl FnOnce() -> Result<String, io::Error> {
    move || std::env::var(key).or_else(|_| Ok(String::default()))
}

fn string2u128(s: String) -> Result<u128, io::Error> {
    let ohex: Option<&str> = s.strip_prefix("0x");
    let Some(hex) = ohex else {
        return str::parse(&s).map_err(io::Error::other);
    };

    u128::from_str_radix(hex, 16).map_err(io::Error::other)
}

fn io_bind<F, G, T, U, E>(impure: F, pure: G) -> impl FnOnce() -> Result<U, E>
where
    F: FnOnce() -> Result<T, E>,
    G: Fn(T) -> Result<U, E>,
{
    move || {
        let t: T = impure()?;
        pure(t)
    }
}

fn io_u128() -> impl FnOnce() -> Result<u128, io::Error> {
    io_bind(io_envkey2val("ENV_INTEGER"), string2u128)
}

fn io_mode() -> impl FnOnce() -> Result<Mode, io::Error> {
    io_bind(io_envkey2val("ENV_MODE"), |s| str::parse(&s))
}

fn mode2u2hash(m: Mode) -> impl Fn(u128) -> u64 {
    let mask: u128 = match m {
        Mode::Octet => 0xff,
        Mode::Word => 0xffff,
        Mode::Dword => 0xffff_ffff,
        Mode::Qword => 0xffff_ffff_ffff_ffff,
        Mode::Dqword => 0xffff_ffff_ffff_ffff_ffff_ffff_ffff_ffff,
    };
    move |u: u128| {
        let x: u128 = u & mask;
        match m {
            Mode::Octet => rs_primitive2splitmix64::mix8(x as u8),
            Mode::Word => rs_primitive2splitmix64::mix16(x as u16),
            Mode::Dword => rs_primitive2splitmix64::mix32(x as u32),
            Mode::Qword => rs_primitive2splitmix64::mix(x as u64),
            Mode::Dqword => rs_primitive2splitmix64::mix128(x),
        }
    }
}

fn io_hash() -> impl FnOnce() -> Result<u64, io::Error> {
    || {
        let mode: Mode = io_mode()()?;
        let input: u128 = io_u128()()?;

        let input2hash = mode2u2hash(mode);
        Ok(input2hash(input))
    }
}

fn hash_sink(hash: u64) -> impl FnOnce() -> Result<(), io::Error> {
    move || {
        println!("{hash:016x}");
        Ok(())
    }
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let hash: u64 = io_hash()()?;
        hash_sink(hash)()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
