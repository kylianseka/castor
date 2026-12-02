//! Composants de base portés depuis shadcn/ui (style « new-york », Tailwind v4).

#![allow(
    clippy::needless_pass_by_value,
    reason = "les props des composants Leptos sont reçues par valeur, même lorsqu'on ne fait que les lire"
)]

mod alert_dialog;
mod badge;
mod button;
mod card;
mod checkbox;
mod cn;
mod icon;
mod input;
mod native_select;
mod progress;
mod tabs;

pub use alert_dialog::AlertDialog;
pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
pub use checkbox::Checkbox;
pub use cn::cn;
pub use icon::{Icon, icons};
pub use input::Input;
pub use native_select::NativeSelect;
pub use progress::Progress;
pub use tabs::{TabsList, TabsTrigger};
