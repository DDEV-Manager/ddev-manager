use std::process::Command;
use tokio::process::Command as AsyncCommand;

use crate::ddev::{
    get_ddev_base_args, get_ddev_command, get_enhanced_path, run_ddev_command_async,
};
use crate::error::DdevError;

/// Get a one-time WP Admin login URL for a WordPress project.
///
/// Uses `wp login create` (from the wp-cli/login-command package) to generate
/// a magic login link for the first administrator account. Falls back to a
/// plain `/wp-admin/` URL (which requires manual login) if the package is not
/// installed or no administrator account can be found.
#[tauri::command]
pub async fn get_wp_admin_url(approot: String, primary_url: String) -> Result<String, DdevError> {
    let ddev_cmd = get_ddev_command();
    let enhanced_path = get_enhanced_path();
    let base_args = get_ddev_base_args();
    let fallback_url = format!("{}/wp-admin/", primary_url.trim_end_matches('/'));

    let mut list_args: Vec<&str> = base_args.clone();
    list_args.extend_from_slice(&[
        "wp",
        "user",
        "list",
        "--role=administrator",
        "--field=user_login",
        "--format=csv",
    ]);

    let list_output = AsyncCommand::new(&ddev_cmd)
        .args(&list_args)
        .current_dir(&approot)
        .env("PATH", &enhanced_path)
        .output()
        .await
        .map_err(|e| DdevError::IoError(e.to_string()))?;

    if !list_output.status.success() {
        return Ok(fallback_url);
    }

    let username = String::from_utf8_lossy(&list_output.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();

    if username.is_empty() {
        return Ok(fallback_url);
    }

    let mut login_args: Vec<&str> = base_args;
    login_args.extend_from_slice(&["wp", "login", "create", &username, "--url"]);

    let login_output = AsyncCommand::new(&ddev_cmd)
        .args(&login_args)
        .current_dir(&approot)
        .env("PATH", &enhanced_path)
        .output()
        .await
        .map_err(|e| DdevError::IoError(e.to_string()))?;

    if !login_output.status.success() {
        return Ok(fallback_url);
    }

    let login_url = String::from_utf8_lossy(&login_output.stdout)
        .trim()
        .to_string();

    if login_url.starts_with("http") {
        Ok(login_url)
    } else {
        Ok(fallback_url)
    }
}

/// Check if DDEV is installed
#[tauri::command]
pub async fn check_ddev_installed() -> Result<bool, DdevError> {
    let ddev_cmd = get_ddev_command();
    let enhanced_path = get_enhanced_path();

    // Build full args list (includes "ddev" prefix when using WSL on Windows)
    let mut full_args: Vec<&str> = get_ddev_base_args();
    full_args.push("version");

    match AsyncCommand::new(&ddev_cmd)
        .args(&full_args)
        .env("PATH", &enhanced_path)
        .output()
        .await
    {
        Ok(output) => Ok(output.status.success()),
        Err(_) => Ok(false),
    }
}

/// Get DDEV version information
#[tauri::command]
pub async fn get_ddev_version() -> Result<String, DdevError> {
    run_ddev_command_async(&["version"]).await
}

/// Open project URL in default browser
#[tauri::command]
pub fn open_project_url(url: String) -> Result<(), DdevError> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", &url])
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    Ok(())
}

/// Open project folder in file manager
#[tauri::command]
pub fn open_project_folder(path: String) -> Result<(), DdevError> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| DdevError::IoError(e.to_string()))?;
    }

    Ok(())
}

/// Sync theme menu checkmarks with the current theme
#[tauri::command]
pub fn sync_theme_menu(app_handle: tauri::AppHandle, theme: String) -> Result<(), DdevError> {
    use crate::ThemeMenuItems;
    use std::sync::Mutex;
    use tauri::Manager;

    if let Some(items) = app_handle.try_state::<Mutex<ThemeMenuItems>>() {
        if let Ok(items) = items.lock() {
            let _ = items.light.set_checked(theme == "light");
            let _ = items.dark.set_checked(theme == "dark");
            let _ = items.high_contrast.set_checked(theme == "high-contrast");
            let _ = items.system.set_checked(theme == "system");
        }
    }
    Ok(())
}
