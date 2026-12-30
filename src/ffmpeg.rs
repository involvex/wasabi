//! Where the decoder is. wasabi's download brings a small ffmpeg of its own,
//! in `lib/wasabi` beside `bin`; a build from source uses the system's.
use std::path::{Path, PathBuf};
use std::process::Command;

/// `ffmpeg` or `ffprobe`: from `WASABI_FFMPEG` (a folder, for trying another
/// build), then our own, then the system's.
pub fn command(program: &str) -> Command {
    let chosen = std::env::var_os("WASABI_FFMPEG").map(PathBuf::from);
    let exe = std::env::current_exe().ok();
    let mut command = Command::new(
        find(program, chosen.as_deref(), exe.as_deref()).unwrap_or_else(|| {
            #[cfg(windows)]
            {
                format!("{program}.exe").into()
            }
            #[cfg(not(windows))]
            {
                program.into()
            }
        }),
    );
    hide_window(&mut command);
    command
}

/// Keep a console window from flashing when a GUI process starts ffmpeg.
pub fn hide_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

fn names(program: &str) -> Vec<PathBuf> {
    let mut names = vec![PathBuf::from(program)];
    #[cfg(windows)]
    if !program.ends_with(".exe") {
        names.push(PathBuf::from(format!("{program}.exe")));
    }
    names
}

fn find(program: &str, chosen: Option<&Path>, exe: Option<&Path>) -> Option<PathBuf> {
    let ours = exe.and_then(|exe| Some(exe.parent()?.parent()?.join("lib/wasabi")));
    let dirs = chosen.map(Path::to_path_buf).into_iter().chain(ours);
    for dir in dirs {
        for name in names(program) {
            let path = dir.join(&name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_own_comes_before_the_systems() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("bin/wasabi");
        assert_eq!(find("ffmpeg", None, Some(&exe)), None);
        let ours = dir.path().join("lib/wasabi");
        std::fs::create_dir_all(&ours).unwrap();
        std::fs::write(ours.join("ffmpeg"), b"").unwrap();
        assert_eq!(find("ffmpeg", None, Some(&exe)), Some(ours.join("ffmpeg")));
        assert_eq!(find("ffprobe", None, Some(&exe)), None);
        let chosen = dir.path().join("chosen");
        std::fs::create_dir_all(&chosen).unwrap();
        std::fs::write(chosen.join("ffmpeg"), b"").unwrap();
        assert_eq!(
            find("ffmpeg", Some(&chosen), Some(&exe)),
            Some(chosen.join("ffmpeg"))
        );
    }
}
