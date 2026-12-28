use std::{env, fs, path::PathBuf};

fn word(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_le_bytes());
}
fn dword(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes());
}
fn resource(v: &mut Vec<u8>, ty: u16, id: u16, data: &[u8], flags: u16) {
    dword(v, data.len() as u32);
    dword(v, 32);
    word(v, 0xffff);
    word(v, ty);
    word(v, 0xffff);
    word(v, id);
    dword(v, 0);
    word(v, flags);
    word(v, 0x409);
    dword(v, 0);
    dword(v, 0);
    v.extend(data);
    while v.len() % 4 != 0 {
        v.push(0);
    }
}
fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let ico = fs::read("assets/app.ico").expect("app.ico");
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut res = Vec::new();
    resource(&mut res, 0, 0, &[], 0);
    let mut group = vec![0, 0, 1, 0];
    word(&mut group, count as u16);
    for i in 0..count {
        let e = &ico[6 + i * 16..6 + (i + 1) * 16];
        let size = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        resource(
            &mut res,
            3,
            (i + 1) as u16,
            &ico[offset..offset + size],
            0x1030,
        );
        group.extend(&e[..12]);
        word(&mut group, (i + 1) as u16);
    }
    resource(&mut res, 14, 1, &group, 0x1030);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("launcher.res");
    fs::write(&out, res).unwrap();
    println!("cargo:rustc-link-arg={}", out.display());
}
