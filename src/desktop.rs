use super::*;
pub unsafe fn foreground(w: HWND) -> bool {
    let f = GetForegroundWindow();
    if f == w {
        return true;
    }
    let mut name = [0; 64];
    let n = GetClassNameW(f, name.as_mut_ptr(), 64);
    matches!(
        String::from_utf16_lossy(&name[..n as usize]).as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}
