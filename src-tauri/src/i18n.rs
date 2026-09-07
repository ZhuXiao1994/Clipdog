pub struct TrayText {
    pub show: &'static str,
    pub quick: &'static str,
    pub quit: &'static str,
    pub tooltip: &'static str,
}

pub fn tray_text(language: &str) -> TrayText {
    match language {
        "en" => TrayText { show: "Show Main Window", quick: "Show Frequent", quit: "Quit", tooltip: "Happy Clipboard" },
        "ar" => TrayText { show: "إظهار النافذة الرئيسية", quick: "إظهار المفضلة", quit: "خروج", tooltip: "الحافظة السعيدة" },
        _ => TrayText { show: "显示主窗口", quick: "显示常用区", quit: "退出", tooltip: "剪切板助手" },
    }
}
