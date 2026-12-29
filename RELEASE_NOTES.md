# VoltSpace 0.1.0-alpha.3 · Wire routing and measurements

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.3/VoltSpace-0.1.0-alpha.3-windows-x64-setup.exe)**

## Что нового

- Нажмите **W** на листе 2D, выберите вывод и наведите курсор на второй. Предпросмотр показывает обход корпусов и контактов с учётом подписей. Оранжевый знак **!** предупреждает о переходе к стандартному маршруту. Для существующего провода выберите **Обойти компоненты**.
- Частотомер показывает разброс интервалов. При разбросе свыше 10% частота, период и фаза остаются пустыми в итоговом CSV. Улучшены расчёт RMS, обработка дребезга и точность курсоров.
- Обновлены оформление репозитория, инструкции и шаблоны для участников. Обновлены зависимости экспорта PNG и шрифтов.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 65 элементов, восемь проектов и руководство. Для первого опыта выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

- Preview a 2D wire by hovering over its destination. Select an existing wire and choose **Route around symbols** to reroute it. Label clearance is approximate. Other wires may still cross without joining.
- Measure between samples using the scope cursors. The frequency counter rejects unstable intervals above 10% spread. The analyzer computes one spectrum per capture for display and CSV.
- Updated community guides, PNG compression and export fonts. The runtime uses Bevy's wgpu 30. Tests also validate both WGSL shaders with wgpu 31.
- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.3) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
