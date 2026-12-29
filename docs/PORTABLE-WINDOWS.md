# Clash Verge Portable (Windows x64)

- Unzip the entire archive into a writable directory and run clash-verge.exe. Keep the .portable marker beside it. Microsoft Edge WebView2 Runtime must be available (normally present on Windows 11).
- App settings, subscriptions, configuration files, core data/cache, log files, WebView2 profile and window state are stored in the adjacent data directory. Downloaded core executables are isolated in the sibling cores directory, outside Mihomo’s writable data directory; preserve both directories when moving or upgrading. Close the application before moving it or replacing its binaries; keep the data directory when upgrading.
- Use Settings > Clash > Log Level > Info (memory only) to show Info and higher logs without saving core logs. Application diagnostic logs are independent.
- Portable mode always starts the Sidecar rather than installing or starting the Service. It does not register autostart or URL schemes or run installer-based updates. TUN without the Service requires administrator privileges.
- Do not run a second Clash Verge or Mihomo instance simultaneously. Exit the other instance first rather than stopping an existing service from this portable app.
- Enabling System Proxy changes Windows proxy settings, as intended. Windows itself may record execution traces; this does not mean the application saves its profile or caches outside the portable directory.

Source: https://github.com/excoilgun/clash-verge-rev/tree/feature/portable-memory-logs
