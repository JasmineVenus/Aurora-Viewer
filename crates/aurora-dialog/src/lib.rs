//! Platform file and message dialogs. Android is a compile-only fallback
//! until the Storage Access Framework and Activity result bridge are ready.
//! File requests cancel without touching files; no success is fabricated.

#[cfg(not(target_os = "android"))]
pub use rfd::*;

#[cfg(target_os = "android")]
mod android {
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    pub struct FileDialog;

    impl FileDialog {
        pub fn new() -> Self { Self }
        pub fn set_title(self, _title: impl Into<String>) -> Self { self }
        pub fn set_file_name(self, _name: impl Into<String>) -> Self { self }
        pub fn set_directory(self, _path: impl AsRef<Path>) -> Self { self }
        pub fn add_filter(self, _name: impl Into<String>, _extensions: &[impl ToString]) -> Self { self }
        pub fn pick_file(self) -> Option<PathBuf> { unavailable() }
        pub fn pick_files(self) -> Option<Vec<PathBuf>> { unavailable() }
        pub fn pick_folder(self) -> Option<PathBuf> { unavailable() }
        pub fn pick_folders(self) -> Option<Vec<PathBuf>> { unavailable() }
        pub fn save_file(self) -> Option<PathBuf> { unavailable() }
    }

    fn unavailable<T>() -> Option<T> {
        log::warn!("Android file picker is not implemented; request cancelled");
        None
    }

    #[derive(Clone, Copy, Debug, Default)]
    pub enum MessageLevel {
        #[default]
        Info,
        Warning,
        Error,
    }

    #[derive(Clone, Debug, Default)]
    pub enum MessageButtons {
        #[default]
        Ok,
        OkCancel,
        YesNo,
        YesNoCancel,
        OkCustom(String),
        OkCancelCustom(String, String),
        YesNoCancelCustom(String, String, String),
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MessageDialogResult {
        Ok,
        Cancel,
        Yes,
        No,
        Custom(String),
    }

    #[derive(Default)]
    pub struct MessageDialog {
        title: String,
        description: String,
        level: MessageLevel,
    }

    impl MessageDialog {
        pub fn new() -> Self { Self::default() }
        pub fn set_title(mut self, title: impl Into<String>) -> Self {
            self.title = title.into();
            self
        }
        pub fn set_description(mut self, description: impl Into<String>) -> Self {
            self.description = description.into();
            self
        }
        pub fn set_level(mut self, level: MessageLevel) -> Self {
            self.level = level;
            self
        }
        pub fn set_buttons(self, _buttons: MessageButtons) -> Self { self }
        pub fn show(self) -> MessageDialogResult {
            match self.level {
                MessageLevel::Error => log::error!("{}: {}", self.title, self.description),
                MessageLevel::Warning => log::warn!("{}: {}", self.title, self.description),
                MessageLevel::Info => log::info!("{}: {}", self.title, self.description),
            }
            MessageDialogResult::Cancel
        }
    }
}

#[cfg(target_os = "android")]
pub use android::*;
