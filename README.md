# Mihbara

> **Write, Format, and Export.** — A cross-platform document editor built with Rust.

**Mihbara** provides a page-based writing environment featuring rich-text formatting, Arabic-aware text layout, unsaved work recovery, and document export.

---

## Features

### Page & Layout
- **Page Sizes:** A4, A5, and Letter.
- **Orientation:** Portrait and landscape support.
- **Paragraphs:** Alignment controls and line spacing.
- **Structure:** Headings, numbered lists, and bullet lists.

### Rich Text & Content
- **Typography:** Font selection, font size, text color, **bold**, *italic*, and <u>underline</u>.
- **Elements:** Image and table insertion.
- **Editing Tools:** Find and replace, plus undo and redo history.

### Themes, Recovery & Mobile
- **Themes:** Light and dark mode support.
- **Reliability:** Recovery of unsaved work.
- **Android Input:** Built-in Arabic and English on-screen keyboard for Android.

### File Formats & Export
| Format | Extension | Open / Import | Export | Notes |
| :--- | :--- | :---: | :---: | :--- |
| **Mihbara Document** | `.mhb` | Yes | Yes | Native document format |
| **Plain Text** | `.txt` | Yes | Yes | Plain text support |
| **Microsoft Word** | `.docx` | No | Yes | Export format |
| **PDF** | `.pdf` | No | Yes | Export format |

---

## Platform Support & CI

Desktop builds and tests run via **GitHub Actions** across Ubuntu, Windows, and macOS. Android APK compilation is handled in a separate workflow job and is currently under active development.

| Platform | Build Status | Notes |
| :--- | :---: | :--- |
| **Windows** | Passing | Tested via GitHub Actions |
| **Linux** | Passing | Tested via GitHub Actions (Ubuntu) |
| **macOS** | Passing | Tested via GitHub Actions |
| **Android** | Under Development | Experimental; encountering an `eframe` Android activity/feature compatibility issue |

---

## Getting Started

### Requirements
- **Rust** (stable toolchain)
- **Cargo**

### Clone & Build

Clone the repository:

```bash
git clone [https://github.com/bara513/mihbara.git](https://github.com/bara513/mihbara.git)
cd mihbara
