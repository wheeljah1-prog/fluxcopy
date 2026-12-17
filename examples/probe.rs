//! Timing probe for per-file overheads (development only).
//! Usage: cargo run --release --example probe -- <dir with small files> <scratch dir>
use std::{fs, io::Write, path::Path, time::Instant};

fn xxh(p: &Path) -> u128 {
    xxhash_rust::xxh3::xxh3_128(&fs::read(p).unwrap())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (src, out) = (Path::new(&args[1]), Path::new(&args[2]));
    let files: Vec<_> = fs::read_dir(src).unwrap().map(|e| e.unwrap().path()).take(2000).collect();
    type Variant = (&'static str, fn(&Path, &Path));
    let variants: [Variant; 5] = [
        ("copy", |s, d| {
            fs::copy(s, d).unwrap();
        }),
        ("copy + hash src", |s, d| {
            fs::copy(s, d).unwrap();
            xxh(s);
        }),
        ("copy + hash dst", |s, d| {
            fs::copy(s, d).unwrap();
            xxh(d);
        }),
        ("read, write, hash buffer", |s, d| {
            let data = fs::read(s).unwrap();
            fs::File::create(d).unwrap().write_all(&data).unwrap();
            xxhash_rust::xxh3::xxh3_128(&data);
        }),
        ("read, write, hash buffer + reread dst", |s, d| {
            let data = fs::read(s).unwrap();
            fs::File::create(d).unwrap().write_all(&data).unwrap();
            assert_eq!(xxhash_rust::xxh3::xxh3_128(&data), xxh(d));
        }),
    ];
    for (name, run) in variants {
        let dir = out.join(name.replace([',', '+', ' '], "_"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let start = Instant::now();
        for f in &files {
            run(f, &dir.join(f.file_name().unwrap()));
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / files.len() as f64;
        println!("{name:40} {us:7.0} us/file");
    }
}
