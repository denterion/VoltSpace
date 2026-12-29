# VoltSpace 0.1.0-alpha.4 · Workspace and wire spacing

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.4/VoltSpace-0.1.0-alpha.4-windows-x64-setup.exe)**

## Что нового

- Сохраните проекты и закройте VoltSpace. При следующем запуске из той же папки нажмите **Открыть прошлые вкладки**. Редактор открывает до десяти локальных файлов в прежнем порядке и возвращает активную вкладку. Для аварийных снимков используйте **Файл → Восстановление**.
- На листе 2D нажмите **W** и выберите два контакта. При наличии места провод огибает имена соседних узлов и отступает от параллельных проводов на деление сетки. Пересечение без узла не соединяет цепи. На плотных схемах проверьте маршрут перед подтверждением.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 65 элементов, восемь проектов и руководство. Для первого опыта выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

- Choose **Reopen previous tabs** on the welcome screen after a normal exit. Up to ten saved local files reopen in tab order. Missing or invalid files are skipped and reported. Use File → Recovery for crash snapshots.
- In the schematic, press **W** and select two contacts. Routing now accounts for neighboring node names and prefers a one-grid gap between parallel wires. Check the preview on dense sheets. Crossing does not create an electrical junction.
- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.4) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
