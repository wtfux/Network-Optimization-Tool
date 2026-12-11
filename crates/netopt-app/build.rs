use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};
use std::env;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

/// Standard Windows multi-DPI icon sizes (Explorer, Taskbar, Alt+Tab, Start Menu, High-DPI).
const ICO_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root");
    let source_icon = workspace_root.join("assets").join("icon.webp");

    println!("cargo:rerun-if-changed={}", source_icon.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let decoded = image::open(&source_icon).unwrap_or_else(|err| {
        panic!(
            "Failed to open workspace icon at {}: {err}",
            source_icon.display()
        )
    });

    // Center-crop to a clean square if source dimensions aren't 1:1
    let square = center_crop_square(decoded);

    // 1. Emit a compact, crisp 64x64 PNG for the in-app GPUI titlebar brand icon
    let titlebar_png = encode_png(&square.resize_exact(64, 64, FilterType::Lanczos3));
    fs::write(out_dir.join("titlebar_icon.png"), &titlebar_png)
        .expect("write OUT_DIR/titlebar_icon.png");

    // 2. Build a multi-resolution PNG-compressed Windows .ico container
    let ico_bytes = build_multi_res_ico(&square, ICO_SIZES);
    let ico_path = out_dir.join("app.ico");
    fs::write(&ico_path, &ico_bytes).expect("write OUT_DIR/app.ico");

    // 3. Embed Resource ID 1 (`1 ICON`) + Win32 VS_VERSION_INFO metadata for Windows Explorer
    //    Properties, Taskbar, Alt+Tab, Task Manager, and `gpui_platform_windows::load_icon()`.
    #[cfg(target_os = "windows")]
    {
        let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".into());
        let parts: Vec<u16> = version
            .split('.')
            .filter_map(|s| s.parse::<u16>().ok())
            .collect();
        let maj = parts.first().copied().unwrap_or(0);
        let min = parts.get(1).copied().unwrap_or(1);
        let pat = parts.get(2).copied().unwrap_or(0);

        let rc_content = format!(
            r#"1 ICON "app.ico"

1 VERSIONINFO
FILEVERSION {maj},{min},{pat},0
PRODUCTVERSION {maj},{min},{pat},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "NOT - Network Optimization Tool\0"
            VALUE "FileDescription", "NOT - Network Optimization Tool\0"
            VALUE "FileVersion", "{maj}.{min}.{pat}.0\0"
            VALUE "InternalName", "NOT\0"
            VALUE "OriginalFilename", "NOT.exe\0"
            VALUE "ProductName", "NOT\0"
            VALUE "ProductVersion", "{maj}.{min}.{pat}.0\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
        );

        let rc_path = out_dir.join("app_resources.rc");
        fs::write(&rc_path, rc_content).expect("write OUT_DIR/app_resources.rc");
        embed_resource::compile(&rc_path, embed_resource::NONE)
            .manifest_optional()
            .expect("embed Windows icon and version resources");
    }
}

fn center_crop_square(img: DynamicImage) -> DynamicImage {
    let (w, h) = img.dimensions();
    if w == h {
        return img;
    }
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    img.crop_imm(x, y, side, side)
}

fn encode_png(img: &DynamicImage) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png)
        .expect("encode PNG frame");
    buf.into_inner()
}

fn build_multi_res_ico(square: &DynamicImage, sizes: &[u32]) -> Vec<u8> {
    let frames: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&sz| {
            let resized = square.resize_exact(sz, sz, FilterType::Lanczos3);
            (sz, encode_png(&resized))
        })
        .collect();

    let count = frames.len() as u16;
    let header_size = 6usize + (frames.len() * 16);
    let total_size = header_size + frames.iter().map(|(_, b)| b.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total_size);

    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // Reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // Type = 1 (ICO)
    out.extend_from_slice(&count.to_le_bytes()); // Image count

    // ICONDIRENTRY table (16 bytes per frame)
    let mut offset = header_size as u32;
    for (sz, bytes) in &frames {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        out.push(dim); // bWidth
        out.push(dim); // bHeight
        out.push(0); // bColorCount
        out.push(0); // bReserved
        out.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        out.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes()); // dwBytesInRes
        out.extend_from_slice(&offset.to_le_bytes()); // dwImageOffset
        offset += bytes.len() as u32;
    }

    // PNG payloads
    for (_, bytes) in &frames {
        out.extend_from_slice(bytes);
    }

    out
}
