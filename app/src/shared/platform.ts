// Detects the OS to pick shortcuts (⌘ on Mac, Ctrl on Windows).
export const isMac = navigator.userAgent.includes("Mac");
export const isWindows = navigator.userAgent.includes("Windows");
