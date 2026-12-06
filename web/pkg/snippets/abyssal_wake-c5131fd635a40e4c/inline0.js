
export function get_configured_asset_path() {
    if (typeof window !== 'undefined' && typeof window.__ABYSSAL_ASSET_PATH === 'string') {
        return window.__ABYSSAL_ASSET_PATH;
    }
    return 'assets';
}
