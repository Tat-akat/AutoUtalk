// 单页 UI，无框架；页面本体在 ui/index.html，编译期原样嵌入（include_str!）。
// 视觉跟官网同款「纸 + 墨 + 朱红」；流程按「还差几步 → 一个按钮」组织。改页面直接改 ui/index.html。
pub const PAGE: &str = include_str!("ui/index.html");
