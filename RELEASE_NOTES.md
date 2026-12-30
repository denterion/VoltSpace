# VoltSpace 0.1.0-alpha.7 · Recovery snapshots

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.7/VoltSpace-0.1.0-alpha.7-windows-x64-setup.exe)**

## Что нового

- После сбоя запустите VoltSpace из той же рабочей папки. Поиск снимков идёт в фоне. Откройте **Восстановление** на стартовом экране или **Файл → Восстановление** в редакторе.
- В списке видны до 64 последних снимков с указанием возраста. Раньше порядок файлов в папке мог скрыть самый свежий снимок.
- Нажмите **Обновить список**, чтобы повторить поиск без перезапуска. Для повреждённого файла наведите указатель на «Ошибка чтения». Сохраните восстановленную копию под новым именем.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 65 элементов, восемь проектов и руководство. Для первого опыта выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

- Recovery snapshots are discovered in the background. Open **Recovery** on the welcome screen or **File → Recovery** in the editor.
- Choose **Refresh list** to scan the working directory again. The 64 most recently modified snapshots appear newest first, with their age. Hover over disabled entries for error details.
- Save the recovered copy under a new name. Opening a snapshot leaves the original intact.
- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.7) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
