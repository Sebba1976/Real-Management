## Real Management v0.12.0

The standalone Windows application now includes a safe in-app GitHub Release update checker.

- Open Settings → Software updates and select Check for updates.
- Compare the packaged semantic version with the latest public GitHub Release.
- Open the release page or download the Windows installer when an update is available.
- Keep installation explicit; the app does not silently replace or execute binaries.

Windows installers are included as unsigned test packages. Browser deployment remains the shared frontend hosted on GitHub Pages; the Rust/SQLite authority is packaged in the desktop installers.
