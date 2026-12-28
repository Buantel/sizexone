pub const CATEGORIES: [&str; 9] = [
    "video", "images", "audio", "archives", "apps", "documents", "code", "system", "other",
];

/// Index into [`CATEGORIES`], decided by file extension.
pub fn category_of(name: &str) -> u8 {
    let Some((_, ext)) = name.rsplit_once('.') else { return 8 };
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg" => 0,
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "tif" | "tiff" | "psd"
        | "raw" | "cr2" | "nef" | "svg" | "ico" => 1,
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => 2,
        "zip" | "7z" | "rar" | "gz" | "tar" | "xz" | "bz2" | "zst" | "iso" | "cab" | "tgz" => 3,
        "exe" | "msi" | "msix" | "appx" | "apk" | "jar" => 4,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "csv"
        | "rtf" | "odt" | "epub" | "pst" | "ost" => 5,
        "js" | "ts" | "tsx" | "jsx" | "rs" | "py" | "c" | "h" | "cpp" | "hpp" | "cs" | "java"
        | "go" | "json" | "html" | "css" | "map" | "pdb" | "lib" | "rlib" | "rmeta" | "o"
        | "obj" | "pyc" | "wasm" | "sql" | "pack" => 6,
        "dll" | "sys" | "dat" | "etl" | "evtx" | "vhd" | "vhdx" | "mui" | "dmp" | "log"
        | "node" | "tmp" | "ttf" => 7,
        _ => 8,
    }
}
