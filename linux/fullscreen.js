// Mutter reports logical coordinates. Allow rounding at fractional scale.
export function coversMonitor(rect, monitor) {
    return rect.x <= monitor.x + 1 && rect.y <= monitor.y + 1 &&
        rect.x + rect.width >= monitor.x + monitor.width - 1 &&
        rect.y + rect.height >= monitor.y + monitor.height - 1;
}

export function hasFullscreen(display, monitor, windows, types) {
    if (display.get_monitor_in_fullscreen(monitor.index))
        return true;

    return windows.some(win => {
        if (win.minimized || !win.showing_on_its_workspace())
            return false;
        const type = win.get_window_type();
        if (type === types.DESKTOP || type === types.DOCK)
            return false;
        if (win.is_fullscreen() && win.get_monitor() === monitor.index)
            return true;
        if (type !== types.NORMAL && type !== types.DIALOG)
            return false;
        const rect = win.get_frame_rect();
        return coversMonitor(rect, monitor);
    });
}
