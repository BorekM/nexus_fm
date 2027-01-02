//! A lifetime marker for Setup/Uninstall; multiple application instances are allowed.
use std::io;
use windows::{
    core::w,
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::Threading::CreateMutexW,
    },
};

pub struct Running(HANDLE);

impl Running {
    pub fn new() -> io::Result<Self> {
        // Keep this name in sync with AppMutex in packaging/windows/nexus-fm.iss.
        unsafe { CreateMutexW(None, false, w!("Local\\NexusFM.Running")) }
            .map(Self)
            .map_err(|error| {
                io::Error::other(crate::i18n::format!(
                    "Nelze zaregistrovat běžící Nexus FM: {error}",
                    "Cannot register the running Nexus FM instance: {error}"
                ))
            })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_instances_can_hold_the_installer_marker() {
        let first = Running::new().unwrap();
        let second = Running::new().unwrap();
        drop(first);
        assert!(!second.0.is_invalid());
    }
}
