use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // The title bar and Explorer use the same two-colour hexagon.
    let mut ico = vec![0, 0, 1, 0, 3, 0];
    let mut data = Vec::new();
    for size in [16i32, 32, 64] {
        let mut rgba = Vec::new();
        for row in 0..size {
            for col in 0..size {
                let x = (col as f32 + 0.5) / size as f32 - 0.5;
                let y = (row as f32 + 0.5) / size as f32 - 0.5;
                let d = (x.abs() * 1.155).max(y.abs() + x.abs() * 0.577);
                let color = if d > 0.49 {
                    [0, 0, 0, 0]
                } else if d > 0.425 || (x + y * 0.577).abs() < 0.034 {
                    [25, 37, 33, 255]
                } else if x + y * 0.577 < 0. {
                    [245, 105, 64, 255]
                } else {
                    [32, 156, 153, 255]
                };
                rgba.extend(color);
            }
        }
        fs::write(out.join(format!("icon{size}.rgba")), &rgba).unwrap();
        let stride = size as usize * 4;
        let mask_len = ((size + 31) / 32) * 4 * size;
        ico.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((40 + size * size * 4 + mask_len).to_le_bytes());
        ico.extend((54 + data.len() as u32).to_le_bytes());
        for word in [40, size, 2 * size, 0x200001, 0, 0, 0, 0, 0, 0] {
            data.extend(word.to_le_bytes());
        }
        for row in rgba.chunks_exact(stride).rev() {
            for p in row.as_chunks::<4>().0 {
                data.extend([p[2], p[1], p[0], p[3]]);
            }
        }
        data.resize(data.len() + mask_len as usize, 0);
    }
    ico.extend(data);
    let path = out.join("territory.ico");
    fs::write(&path, ico).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon(path.to_str().unwrap())
            .compile()
            .unwrap();
    }
}
