//! Store distributions never offer a replacement from an upstream channel.
#[test]
fn no_upstream_update_entry_points() {
    let main = include_str!("../src/main.rs").replace("\r\n", "\n");
    let app = include_str!("../src/app.rs");
    let menus = include_str!("../src/menus.rs");
    assert!(main.contains("#[cfg(all(test, not(target_arch = \"wasm32\")))]\nmod updates;"));
    for source in [main.as_str(), app, menus] {
        for forbidden in ["updates::finish_helper(", ".updates.", "craft_update::", "crate::updates::Updates"] {
            assert!(!source.contains(forbidden), "upstream path: {forbidden}");
        }
    }
    assert!(app.contains("Some(\"updates\") => self.show_update_policy()"));
    assert!(menus.contains("app.show_update_policy()"));
}
