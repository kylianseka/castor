#![allow(
    clippy::needless_pass_by_value,
    reason = "les props des composants Leptos sont reçues par valeur, même lorsqu'on ne fait que les lire"
)]

mod capture_panel;
mod command_palette;
mod context_sidebar;
mod focus_bar;
mod focus_screen;
mod new_task_form;
mod resource_panel;
mod settings_panel;
mod task_item;
mod task_panel;
mod today_panel;
pub mod ui;

pub use capture_panel::CapturePanel;
pub use command_palette::{CommandPalette, PaletteOpen};
pub use context_sidebar::ContextSidebar;
pub use focus_bar::{FocusBar, provide_focus_signal};
pub use focus_screen::FocusScreen;
pub use settings_panel::SettingsPanel;
pub use task_item::ExpandedTask;
pub use task_panel::TaskPanel;
pub use today_panel::TodayPanel;
