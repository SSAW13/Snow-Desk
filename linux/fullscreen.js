// Mutter reports logical coordinates. Allow rounding at fractional scale.
export function coversMonitor(rect, monitor) {
    return rect.x <= monitor.x + 1 && rect.y <= monitor.y + 1 &&
        rect.x + rect.width >= monitor.x + monitor.width - 1 &&
        rect.y + rect.height >= monitor.y + monitor.height - 1;
}

export function hasFullscreen(display, monitors, workspace, types) {
    if (monitors.some(m => display.get_monitor_in_fullscreen(m.index)))
        return true;

    return workspace.list_windows().some(win => {
        if (win.minimized || !win.showing_on_its_workspace())
            return false;
        const type = win.get_window_type();
        if (type === types.DESKTOP || type === types.DOCK)
            return false;
        if (win.is_fullscreen())
            return true;
        if (type !== types.NORMAL && type !== types.DIALOG)
            return false;
        const rect = win.get_frame_rect();
        return monitors.some(m => coversMonitor(rect, m));
    });
}
