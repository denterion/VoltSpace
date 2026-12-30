# VoltSpace 0.1.0-alpha.6 · Multi-file drag and drop

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.6/VoltSpace-0.1.0-alpha.6-windows-x64-setup.exe)**

## Что нового

- Перетащите до десяти проектов в окно редактора или на стартовый экран. Каждый откроется как отдельная копия. Поддерживается и расширение `.VOLTSPACE`.
- Обычные архивы, резервные копии и аварийные снимки теперь открываются в фоне. Нажмите **Esc** или **Отмена**, чтобы отменить загрузку после обработки текущего файла.
- Если один архив повреждён, редактор покажет его имя и откроет остальные. При превышении лимита разделите файлы на несколько групп.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 65 элементов, восемь проектов и руководство. Для первого опыта выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

- Drop up to ten project files on the editor or welcome screen to open independent copies. Uppercase extensions work too. Save the copies you want to keep.
- Opening archives, backups and recovery snapshots now uses the background loader. Press **Esc** to cancel after the current file finishes.
- Valid projects still open if one file is damaged. The editor reports skipped filenames. Groups larger than ten projects are rejected.
- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.6) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
