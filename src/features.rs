pub struct URL {
    pub direction: String,
}

impl Default for URL {
    fn default() -> Self {
        Self { direction: String::new() }
    }
}


use std::process::Command;

pub fn run_yt_dlp(dir: &str) -> Result<(), String> {
    let download_dir = get_downloads_dir()?;

    #[cfg(target_os = "windows")]
    let output = Command::new("cmd")
        .args([
            "/C",
            "yt-dlp",
            "-P"])
        .arg(download_dir)
        .args(["-f",
            "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b",
            "--merge-output-format",
            "mp4",
            dir,
        ])
        .output();

    #[cfg(not(target_os = "windows"))]
    let output = Command::new("yt-dlp")
        .arg("-P")
        .arg(&download_dir)
        .args([
            "-f",
            "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b",
            "--merge-output-format",
            "mp4",
            dir,
        ])
        .output();

    match output {
        Ok(out) if out.status.success() => Ok(()),
        Ok(_) => {
            Err("Finalizado con posibles errores".to_string())
        },
        Err(e) => Err(format!("No se pudo ejecutar yt-dlp: {e}")),
    }
}

pub fn run_yt_dlp_mode_mp3(dir: &str) -> Result<(), String> {
    let download_dir = get_downloads_dir()?;

    #[cfg(target_os = "windows")]
    let output = Command::new("cmd")
        .args([
            "/C",
            "yt-dlp",
            "-P"])
        .arg(download_dir)
        .args(["-x",
            "--audio-format",
            "mp3",
            dir,
        ])
        .output();

    // yt-dlp -x --audio-format mp3 "URL_DEL_VIDEO"

    #[cfg(not(target_os = "windows"))]
    let output = Command::new("yt-dlp")
        .arg("-P")
        .arg(&download_dir)
        .args([
            "-f",
            "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b",
            "--merge-output-format",
            "mp4",
            dir,
        ])
        .output();

    match output {
        Ok(out) if out.status.success() => Ok(()),
        Ok(_) => {
            Err("Finalizado con posibles errores".to_string())
        },
        Err(e) => Err(format!("No se pudo ejecutar yt-dlp: {e}")),
    }
}

use std::path::PathBuf;
fn get_downloads_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("USERPROFILE")
        .ok_or_else(|| "No se encontró USERPROFILE".to_string())?;

    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("HOME")
        .ok_or_else(|| "No se encontró HOME".to_string())?;

    let mut path = PathBuf::from(base);
    path.push("Downloads");
    Ok(path)
}