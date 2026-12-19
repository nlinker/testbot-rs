use std::path::PathBuf;

/// The bot's bwapi-data folder: derived from where testbot.dll itself is
/// loaded from, so logs and dumps stay with the bot whatever cwd or env
/// the launcher provides. Falls back to the working directory.
pub fn data_dir() -> PathBuf {
    dll_data_dir().unwrap_or_default()
}

/// Path of an output file inside the bot's bwapi-data folder.
pub fn data_path(name: &str) -> PathBuf {
    data_dir().join(name)
}

/// The bwapi-data folder that contains this dll. The dll usually sits in
/// its ai subfolder.
#[cfg(windows)]
fn dll_data_dir() -> Option<PathBuf> {
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
        GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    };
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    let mut module = core::ptr::null_mut();
    // Any function address inside this dll pins its module handle
    let address = (dll_data_dir as *const ()) as *const u16;
    if unsafe { GetModuleHandleExW(flags, address, &mut module) } == 0 {
        return None;
    }
    let mut buffer = [0u16; 1024];
    let length =
        unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if length == 0 || length >= buffer.len() {
        return None;
    }
    let mut dir = PathBuf::from(String::from_utf16_lossy(&buffer[..length]))
        .parent()?
        .to_path_buf();
    if dir
        .file_name()?
        .to_string_lossy()
        .eq_ignore_ascii_case("ai")
    {
        dir = dir.parent()?.to_path_buf();
    }
    Some(dir)
}

#[cfg(not(windows))]
fn dll_data_dir() -> Option<PathBuf> {
    None
}
