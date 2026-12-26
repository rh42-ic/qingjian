//! 查找并启动青简设置程序（`qingjian-settings`）。
//!
//! 打包（`/usr/bin`）与源码安装（`<prefix>/bin`）都把 `qingjian-settings` 装在
//! `qingjian-linux-ibus` 同目录；优先找同目录的可执行文件，找不到再按 `PATH` 回退。

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// IBus 属性栏里「青简设置」菜单项的键名，与 `ibus-libpinyin` 等引擎一致。
pub const PROPERTY_SETUP: &str = "setup";

/// 设置程序的可执行文件名。
pub const SETTINGS_BINARY: &str = "qingjian-settings";

/// 供组件 XML `<setup>` 使用的设置程序路径：与 `<exec>` 同目录的 `qingjian-settings`。
pub fn setup_path_for(executable: &str) -> String {
    let path = Path::new(executable);
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => {
            dir.join(SETTINGS_BINARY).to_string_lossy().into_owned()
        }
        _ => SETTINGS_BINARY.to_owned(),
    }
}

/// 按当前前端可执行文件路径推导出要启动的设置程序；同目录不存在或不可执行时回退到 `PATH`。
pub fn command_for_executable(executable: &Path) -> PathBuf {
    if let Some(dir) = executable.parent()
        && !dir.as_os_str().is_empty()
    {
        let sibling = dir.join(SETTINGS_BINARY);
        if is_executable(&sibling) {
            return sibling;
        }
    }
    PathBuf::from(SETTINGS_BINARY)
}

/// 异步拉起设置程序；后台线程回收子进程，避免引擎进程常驻期间留下僵尸进程。
pub fn launch() {
    let command = std::env::current_exe()
        .map(|exe| command_for_executable(&exe))
        .unwrap_or_else(|_| PathBuf::from(SETTINGS_BINARY));
    launch_command(&command);
}

fn launch_command(command: &Path) {
    match Command::new(command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            tracing::info!(command = %command.display(), pid = child.id(), "launched settings");
            if let Err(error) = std::thread::Builder::new()
                .name("qingjian-settings-reaper".to_owned())
                .spawn(move || {
                    let _ = child.wait();
                })
            {
                tracing::warn!(%error, "failed to spawn settings reaper thread");
            }
        }
        Err(error) => {
            tracing::warn!(command = %command.display(), %error, "failed to launch settings");
        }
    }
}

fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|metadata| metadata.is_file() && (metadata.permissions().mode() & 0o111 != 0))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_path_sits_next_to_engine_executable() {
        assert_eq!(
            setup_path_for("/usr/bin/qingjian-linux-ibus"),
            "/usr/bin/qingjian-settings"
        );
        assert_eq!(
            setup_path_for("/home/alice/.local/bin/qingjian-linux-ibus"),
            "/home/alice/.local/bin/qingjian-settings"
        );
        assert_eq!(setup_path_for("qingjian-linux-ibus"), "qingjian-settings");
    }

    #[test]
    fn command_prefers_executable_sibling_and_falls_back_to_path() {
        let dir =
            std::env::temp_dir().join(format!("qingjian-ibus-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let engine = dir.join("qingjian-linux-ibus");
        let sibling = dir.join(SETTINGS_BINARY);

        assert_eq!(
            command_for_executable(&engine),
            PathBuf::from(SETTINGS_BINARY)
        );

        std::fs::write(&sibling, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            command_for_executable(&engine),
            PathBuf::from(SETTINGS_BINARY)
        );

        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(command_for_executable(&engine), sibling);

        std::fs::remove_dir_all(&dir).ok();
    }
}
