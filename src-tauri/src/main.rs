// 在 Windows Release 模式下隐藏多余的控制台黑窗
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Candy World（糖果世界）桌面端入口函数
fn main() {
    candy_world_lib::run()
}
