# Export: console is a non-modal dialog

- **2026-12-19: The console extends AcceptDialog with the global dialog look and exclusive off.** Alternatives: GlobalDialog wrapper with its dimmed backdrop; custom Window plus Panel. Why: the backdrop and modality would block File > Cancel export while watching a live log; AcceptDialog gets the theme panel for free (TP-152).
