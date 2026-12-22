// The workspace list and Shell actors can change at different times during
// mapping and workspace switches. Include visible surfaces on other monitors.
export function visibleWindows(shell) {
    const workspace = shell.workspace_manager.get_active_workspace();
    const windows = new Set(workspace.list_windows().filter(win =>
        !win.minimized && win.showing_on_its_workspace()));
    for (const actor of shell.get_window_actors()) {
        if (!actor.mapped || !actor.visible)
            continue;
        const win = actor.get_meta_window();
        if (win && !win.minimized && win.located_on_workspace(workspace))
            windows.add(win);
    }
    const focused = shell.display.get_focus_window();
    if (focused && !focused.minimized && focused.located_on_workspace(workspace))
        windows.add(focused);
    return [...windows];
}

// Use frame bounds, not shadows. Touching a shared edge doesn't occupy the
// next monitor. A maximized window may extend a few pixels past its monitor.
export function isOccupied(display, monitor, windows, types) {
    if (display.get_monitor_in_fullscreen(monitor.index))
        return true;

    return windows.some(win => {
        const type = win.get_window_type();
        if (type !== types.NORMAL && type !== types.DIALOG &&
            type !== types.MODAL_DIALOG && type !== types.UTILITY)
            return false;
        const rect = win.get_frame_rect();
        if (rect.width <= 0 || rect.height <= 0)
            return false;
        if (win.is_fullscreen() || win.is_maximized()) {
            if (win.get_monitor() === monitor.index)
                return true;
            // A fullscreen surface can span multiple displays.
            return rect.x <= monitor.x + 1 && rect.y <= monitor.y + 1 &&
                rect.x + rect.width >= monitor.x + monitor.width - 1 &&
                rect.y + rect.height >= monitor.y + monitor.height - 1;
        }
        return rect.x < monitor.x + monitor.width && rect.x + rect.width > monitor.x &&
            rect.y < monitor.y + monitor.height && rect.y + rect.height > monitor.y;
    });
}
