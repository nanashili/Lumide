use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tauri::command;

// Platform-specific CLI paths
#[cfg(unix)]
fn get_cli_script_path() -> Result<std::path::PathBuf, String> {
   let home = std::env::var("HOME").map_err(|_| "Failed to get home directory".to_string())?;
   Ok(std::path::PathBuf::from(home)
      .join(".local")
      .join("bin")
      .join("lumide"))
}

#[cfg(windows)]
fn get_cli_script_path() -> Result<std::path::PathBuf, String> {
   let home = std::env::var("USERPROFILE")
      .map_err(|_| "Failed to get user profile directory".to_string())?;
   Ok(std::path::PathBuf::from(home)
      .join(".lumide")
      .join("bin")
      .join("lumide.cmd"))
}

#[command]
pub fn check_cli_installed() -> Result<bool, String> {
   let cli_path = get_cli_script_path()?;
   Ok(cli_path.exists())
}

#[cfg(unix)]
#[command]
pub fn install_cli_command() -> Result<String, String> {
   let cli_path = get_cli_script_path()?;
   let bin_dir = cli_path
      .parent()
      .ok_or_else(|| "Failed to get parent directory".to_string())?;

   // Create the CLI launcher script content
   let script_content = r#"#!/bin/bash
# Lumide CLI launcher

# Try to find Lumide.app in common locations
if [ -d "/Applications/Lumide.app" ]; then
    open -a "/Applications/Lumide.app" "$@"
elif [ -d "$HOME/Applications/Lumide.app" ]; then
    open -a "$HOME/Applications/Lumide.app" "$@"
else
    # Fallback: try to open by name (macOS will search)
    open -a "Lumide" "$@"
fi
"#;

   // Create the bin directory if it doesn't exist
   if !bin_dir.exists() {
      fs::create_dir_all(bin_dir).map_err(|e| format!("Failed to create directory: {}", e))?;
   }

   // Write the script
   fs::write(&cli_path, script_content)
      .map_err(|e| format!("Failed to write CLI script: {}", e))?;

   // Make the script executable
   let mut perms = fs::metadata(&cli_path)
      .map_err(|e| format!("Failed to get file permissions: {}", e))?
      .permissions();
   perms.set_mode(0o755);
   fs::set_permissions(&cli_path, perms)
      .map_err(|e| format!("Failed to set executable permissions: {}", e))?;

   Ok(format!(
      "CLI command installed successfully at {}.\n\nNote: Make sure {} is in your PATH. Add this \
       to your ~/.zshrc or ~/.bashrc:\nexport PATH=\"$HOME/.local/bin:$PATH\"",
      cli_path.display(),
      bin_dir.display()
   ))
}

#[cfg(windows)]
#[command]
pub fn install_cli_command() -> Result<String, String> {
   let cli_path = get_cli_script_path()?;
   let bin_dir = cli_path
      .parent()
      .ok_or_else(|| "Failed to get parent directory".to_string())?;

   // Create the bin directory if it doesn't exist
   if !bin_dir.exists() {
      fs::create_dir_all(bin_dir).map_err(|e| format!("Failed to create bin directory: {}", e))?;
   }

   // Create the CLI launcher batch script content
   let script_content = r#"@echo off
REM Lumide CLI launcher for Windows

REM Try to find Lumide.exe in common locations
if exist "%LOCALAPPDATA%\Programs\Lumide\Lumide.exe" (
    start "" "%LOCALAPPDATA%\Programs\Lumide\Lumide.exe" %*
) else if exist "%PROGRAMFILES%\Lumide\Lumide.exe" (
    start "" "%PROGRAMFILES%\Lumide\Lumide.exe" %*
) else if exist "%PROGRAMFILES(X86)%\Lumide\Lumide.exe" (
    start "" "%PROGRAMFILES(X86)%\Lumide\Lumide.exe" %*
) else (
    echo Error: Lumide installation not found
    echo Please ensure Lumide is installed in one of the standard locations
    exit /b 1
)
"#;

   // Write the script
   fs::write(&cli_path, script_content)
      .map_err(|e| format!("Failed to write CLI script: {}", e))?;

   let path_instruction = format!(
      "CLI command installed successfully at {}.\n\nTo use 'lumide' from anywhere, add the \
       following directory to your PATH:\n{}\n\nYou can do this by:\n1. Search for 'Environment \
       Variables' in Windows Settings\n2. Edit the 'Path' variable under User variables\n3. Add \
       the directory above\n4. Restart your terminal",
      cli_path.display(),
      bin_dir.display()
   );

   Ok(path_instruction)
}

/// Returns the manual CLI install command that users can copy and run in their terminal
#[cfg(target_os = "macos")]
#[command]
pub fn get_cli_install_command() -> Result<String, String> {
   Ok(
      r#"mkdir -p ~/.local/bin && cat > ~/.local/bin/lumide << 'EOF'
#!/bin/bash
if [ -d "/Applications/Lumide.app" ]; then
    open -a "/Applications/Lumide.app" "$@"
elif [ -d "$HOME/Applications/Lumide.app" ]; then
    open -a "$HOME/Applications/Lumide.app" "$@"
else
    open -a "Lumide" "$@"
fi
EOF
chmod +x ~/.local/bin/lumide"#
         .to_string(),
   )
}

/// Returns the manual CLI install command for Linux
#[cfg(all(unix, not(target_os = "macos")))]
#[command]
pub fn get_cli_install_command() -> Result<String, String> {
   Ok(r#"mkdir -p ~/.local/bin && cat > ~/.local/bin/lumide << 'EOF'
#!/bin/bash
LUMIDE_PATH=$(command -v lumide 2>/dev/null || find /opt /usr/local -name "lumide" -type f 2>/dev/null | head -1)
if [ -n "$LUMIDE_PATH" ] && [ -x "$LUMIDE_PATH" ]; then
    "$LUMIDE_PATH" "$@"
else
    echo "Lumide not found. Please ensure it is installed."
    exit 1
fi
EOF
chmod +x ~/.local/bin/lumide"#
      .to_string())
}

#[cfg(unix)]
#[command]
pub fn uninstall_cli_command() -> Result<String, String> {
   let cli_path = get_cli_script_path()?;

   if !cli_path.exists() {
      return Err("CLI command is not installed".to_string());
   }

   fs::remove_file(&cli_path).map_err(|e| format!("Failed to remove CLI script: {}", e))?;

   Ok("CLI command uninstalled successfully".to_string())
}

/// Returns the manual CLI install command for Windows
#[cfg(windows)]
#[command]
pub fn get_cli_install_command() -> Result<String, String> {
   Ok(r#"mkdir "%USERPROFILE%\.lumide\bin" 2>nul & (
echo @echo off
echo REM Lumide CLI launcher for Windows
echo if exist "%LOCALAPPDATA%\Programs\Lumide\Lumide.exe" ^(
echo     start "" "%LOCALAPPDATA%\Programs\Lumide\Lumide.exe" %%*
echo ^) else if exist "%PROGRAMFILES%\Lumide\Lumide.exe" ^(
echo     start "" "%PROGRAMFILES%\Lumide\Lumide.exe" %%*
echo ^) else ^(
echo     echo Error: Lumide installation not found
echo     exit /b 1
echo ^)
) > "%USERPROFILE%\.lumide\bin\lumide.cmd""#
      .to_string())
}

#[cfg(windows)]
#[command]
pub fn uninstall_cli_command() -> Result<String, String> {
   let cli_path = get_cli_script_path()?;

   if !cli_path.exists() {
      return Err("CLI command is not installed".to_string());
   }

   fs::remove_file(&cli_path).map_err(|e| format!("Failed to remove CLI script: {}", e))?;

   Ok("CLI command uninstalled successfully".to_string())
}
