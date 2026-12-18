pub mod fields;
pub mod theme;
pub mod widgets;

#[cfg(test)]
pub fn open_test_window<V: gpui_kit::Render>(
    cx: &mut gpui_kit::TestAppContext,
    options: gpui_kit::WindowOptions,
    build: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::App) -> gpui_kit::Entity<V> + 'static,
) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<V>) {
    let window = cx.update(|cx| gpui_kit::open_window(options, cx, build));
    cx.foreground_executor().block_test(window).unwrap()
}
