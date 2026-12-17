Mihbara

Mihbara is a cross-platform document editor built with Rust.

Mihbara provides a page-based writing environment with rich-text formatting, Arabic-aware text layout, document recovery, and document export.

Features

- A4, A5, and Letter page layouts.
- Portrait and landscape orientation.
- Font selection, size, color, bold, italic, and underline.
- Paragraph alignment and line spacing.
- Headings, numbered lists, and bullet lists.
- Image and table insertion.
- Find and replace.
- Undo and redo.
- Light and dark themes.
- Recovery of unsaved work.
- Built-in Arabic and English on-screen keyboard for Android.
- PDF and DOCX export.
- Native MHB document format.
- Plain TXT support.

Platform Support

Platform| Build status
Windows| Passing
Linux| Passing
macOS| Passing
Android| Under development

Desktop builds and tests currently pass through GitHub Actions. Android compilation is still being fixed.

Requirements

- Rust stable toolchain
- Cargo

Build

Clone the repository:

git clone https://github.com/bara513/mihbara.git
cd mihbara

Run tests:

cargo test

Run the application:

cargo run

Build release:

cargo build --release

File Formats

- ".mhb" — Native Mihbara document format.
- ".txt" — Plain text.
- ".docx" — Microsoft Word export.
- ".pdf" — PDF export.

Currently, MHB and TXT are supported for opening. DOCX and PDF are export formats.

Android Status

Android support is experimental. The current GitHub Actions build encounters an eframe Android activity/feature compatibility issue.

Continuous Integration

GitHub Actions tests and builds the desktop versions on:

- Ubuntu
- Windows
- macOS

Android APK compilation is handled by a separate workflow job.

Repository

https://github.com/bara513/mihbara

Mihbara — Write, Format, and Export.
