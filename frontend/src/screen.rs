use shared::ContextId;

/// Écran affiché dans la zone principale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Today,
    Context(ContextId),
    Settings,
    Focus,
}
