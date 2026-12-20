#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod reader;

#[derive(Default, Debug)]
pub struct Delta {
    pub name: String,
    pub download: u64,
    pub upload: u64,
}

pub trait Backend: Send {
    fn start(&mut self) -> Result<(), String>;

    fn collect(&mut self) -> Result<Vec<Delta>, String>;

    fn stop(&mut self);
}

pub fn create() -> Box<dyn Backend> {
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsBackend::default())
    }

    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxBackend::default())
    }

    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacBackend::default())
    }
}
