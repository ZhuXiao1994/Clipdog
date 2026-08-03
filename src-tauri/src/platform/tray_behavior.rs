use tauri::tray::MouseButton;

pub(crate) fn should_show_main_window(button: MouseButton, is_double_click: bool) -> bool {
    is_double_click && button == MouseButton::Left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_single_click_does_not_show_main_window() {
        assert!(!should_show_main_window(MouseButton::Left, false));
    }

    #[test]
    fn left_double_click_shows_main_window() {
        assert!(should_show_main_window(MouseButton::Left, true));
    }

    #[test]
    fn right_click_does_not_show_main_window() {
        assert!(!should_show_main_window(MouseButton::Right, true));
    }
}
