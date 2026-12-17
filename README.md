<div align="center">

# 🖋️ Mihbara (محبرة)
### تطبيق سطح مكتب مكتوب بلغة Rust — *واجهة خفيفة وسريعة مع دعم التحرير والتصدير* 💻✨

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/egui%20%2F%20eframe-1E1E1E?style=for-the-badge)](#)
[![Cross-Platform](https://img.shields.io/badge/Desktop-Linux%20%7C%20Windows-2563EB?style=for-the-badge)](#)

[تحميل نسخة Windows](https://www.mediafire.com/file/qc9dkue61w55qa7/mihbara.exe/file) • [تحميل نسخة Linux](https://www.mediafire.com/file/iyssll9fj7v6nga/mihbara/file) • [المستودع على GitHub](https://github.com/bara513/mihbara.git)

</div>

---

## 📖 نبذة عن التطبيق
**Mihbara (محبرة)** هو تطبيق سطح مكتب مبني بلغة **Rust** باستخدام إطار الواجهات **egui / eframe**، يهدف إلى توفير تجربة كتابة وتحرير وتصدير مستندات خفيفة ومباشرة عبر منصات سطح المكتب.

---

## ✨ أبرز المميزات
* **⚡ أداء سريع وخفيف:** مبني بلغة Rust لاستهلاك موارد منخفض واستجابة سريعة على أجهزة سطح المكتب.
* **🔤 دعم الخطوط وتشكيل النصوص:** يعتمد على مكتبات مثل `cosmic-text` و `rustybuzz` لمعالجة النصوص والخطوط العربية.
* **📄 تصدير المستندات:** يدعم تصدير الملفات بصيغ مستندية مثل `.docx` (`docx-rs`) واختيار الملفات عبر نوافذ النظام (`rfd`).
* **🖥️ دعم متعدد المنصات:** يعمل على **Linux** و **Windows** مع متابعة تطوير دعم **macOS** و **Android**.

---

## 📥 التحميل المباشر

| المنصة | حالة البناء | رابط التحميل / ملاحظات |
| :--- | :---: | :--- |
| **Windows** | جاهز | [تحميل mihbara.exe](https://www.mediafire.com/file/qc9dkue61w55qa7/mihbara.exe/file) — نافذة أصلية (`winit` Win32) ودعم التصدير |
| **Linux** | جاهز | [تحميل mihbara](https://www.mediafire.com/file/iyssll9fj7v6nga/mihbara/file) — دعم X11 / Wayland (`winit` / `egui_glow`)، تشكيل النصوص، وتصدير `.docx` |
| **macOS** | قيد التجهيز | بانتظار اعتماد تفاصيل وبناء نسخة macOS |
| **Android** | قيد التطوير | نسخة تجريبية قيد معالجة توافقية `eframe` على أندرويد |

> 💡 **ملاحظة:** على نظام **Linux**، تأكد من إعطاء صلاحية التنفيذ للملف بعد التحميل إذا لزم الأمر (`chmod +x mihbara`).

---

## 🛠️ التقنيات المستخدمة
* **اللغة:** Rust
* **الواجهة والرسوميات:** `eframe` / `egui` / `egui_glow` / `winit`
* **معالجة النصوص والملفات:** `cosmic-text` / `rustybuzz` / `rfd` / `docx-rs`
* **الأتمتة والاختبار:** GitHub Actions

---

## 🚀 تشغيل وبناء المشروع محلياً
إذا كنت ترغب في بناء التطبيق من الكود المصدري وتشغيله على جهازك:

1. **نسخ المستودع:**
   ```bash
   git clone [https://github.com/bara513/mihbara.git](https://github.com/bara513/mihbara.git)
   cd mihbara
   ```

2. **بناء وتشغيل نسخة الإصدار على Linux:**
   ```bash
   cargo build --release
   ./target/release/mihbara
   ```

3. **بناء وتشغيل نسخة الإصدار على Windows (PowerShell):**
   ```powershell
   cargo build --release
   .\target\release\mihbara.exe
   ```

---

## 📂 هيكل المشروع
```text
mihbara/
├── src/             # الكود المصدري للتطبيق ومنطق الواجهة والتصدير
├── Cargo.toml       # إعدادات المشروع والاعتماديات (Rust)
├── Cargo.lock       # أقفال إصدارات الحزم
└── README.md        # توثيق المشروع وروابط التحميل
```

---

## 🔮 خطط التطوير القادمة
- [ ] إتمام بناء وحزم إصدار **macOS** وإضافة رابطه المباشر.
- [ ] حل مشكلات توافقية **Android** لإطلاق إصدار تجريبي مستقر.
- [ ] تحسين أدوات التحرير وخيارات التصدير الإضافية.

---

<div align="center">

تم التطوير بواسطة **[bara513](https://github.com/bara513)** 🖤

</div>
