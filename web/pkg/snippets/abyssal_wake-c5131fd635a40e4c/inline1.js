
export function dom_has_boot_overlay() {
    return typeof document !== 'undefined' && Boolean(document.getElementById('boot-overlay'));
}
export function push_boot_telemetry_to_dom(json_str) {
    if (typeof window !== 'undefined' && typeof window.__abyssalWakeReportProgress === 'function') {
        try { window.__abyssalWakeReportProgress(json_str); } catch (_) {}
    }
}
