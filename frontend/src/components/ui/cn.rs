/// Fusionne des classes Tailwind en résolvant les conflits (la dernière l'emporte),
/// équivalent du `cn()` de shadcn/ui.
pub fn cn(classes: &[&str]) -> String {
    tw_merge::merge::tw_merge_slice(classes)
}

#[cfg(test)]
mod tests {
    use super::cn;

    #[test]
    fn later_class_overrides_conflicting_one() {
        assert_eq!(cn(&["px-2 py-1", "px-4"]), "py-1 px-4");
    }

    #[test]
    fn empty_classes_are_ignored() {
        assert_eq!(cn(&["rounded-md", ""]), "rounded-md");
    }
}
