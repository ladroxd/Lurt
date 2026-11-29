// Puts the Lurt icon and version details into Lurt.exe. An exe with no name, publisher or
// version looks anonymous to Windows and to antivirus scanners.
use std::{env, fs, io::Write, path::PathBuf};

/// Compresses the PDF editor's files into OUT_DIR, from where they're built into the exe.
fn pack_pdf_editor() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    for (dir, names) in [
        ("ui/pdf", &["editor.html", "editor.css", "editor.js"][..]),
        ("assets/pdfedit", &["pdf.min.mjs", "pdf.worker.min.mjs", "pdf-lib.min.js", "jbig2.wasm", "openjpeg.wasm", "qcms_bg.wasm"][..]),
    ] {
        for name in names {
            let from = format!("{dir}/{name}");
            println!("cargo:rerun-if-changed={from}");
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
            gz.write_all(&fs::read(&from).unwrap()).unwrap();
            fs::write(out.join(format!("{name}.gz")), gz.finish().unwrap()).unwrap();
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/lurt.ico");
    pack_pdf_editor();

    let var = |k: &str| env::var(k).unwrap();
    let version = var("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        var("CARGO_PKG_VERSION_MAJOR"),
        var("CARGO_PKG_VERSION_MINOR"),
        var("CARGO_PKG_VERSION_PATCH")
    );
    let description = var("CARGO_PKG_DESCRIPTION");
    let icon = var("CARGO_MANIFEST_DIR").replace('\\', "/") + "/assets/lurt.ico";

    let rc = format!(
        r#"1 ICON "{icon}"

1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "ladroxd"
      VALUE "FileDescription", "Lurt"
      VALUE "Comments", "{description}"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "lurt"
      VALUE "LegalCopyright", "Copyright (c) ladroxd"
      VALUE "OriginalFilename", "Lurt.exe"
      VALUE "ProductName", "Lurt"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let out = PathBuf::from(var("OUT_DIR")).join("lurt.rc");
    fs::write(&out, rc).unwrap();
    embed_resource::compile(&out, embed_resource::NONE).manifest_optional().unwrap();
}
