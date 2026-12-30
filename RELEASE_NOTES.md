# VoltSpace 0.1.0-alpha.8 · Board workbench and video lesson

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.8/VoltSpace-0.1.0-alpha.8-windows-x64-setup.exe)**

## Что нового

В «Справка → Видеоурок» доступен минутный офлайн-урок с паузой и переходами по шагам. [Скачать MP4](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.8/voltspace-intro.mp4).

- Нажмите W и включите «Провода цепочкой» под инструментами библиотеки. Каждый следующий участок начинается с предыдущего вывода. Esc завершает прокладку.
- В окне вольтметра или мультиметра в режиме измерения напряжения выберите «Измерить на…» и деталь. Оба щупа подключаются одной операцией. Если на выводе несколько проводов, сначала проверьте ответвления.
- В окне монтажа выберите Nano или Pico. Смена платы заменяет монтаж, доступна отмена. Это пассивные учебные платы расширения без прошивок и встроенного питания.
- В каталоге 77 позиций, включая 12 новых номиналов на существующих моделях.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 77 позиций каталога, восемь проектов и руководство. Для первого опыта выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

Choose **Help → Video tutorial** for a one-minute offline lesson with playback controls. [Download MP4](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.8/voltspace-intro.mp4).

- Press W and enable **Chain wires** in the library. Press Esc to finish.
- In voltage mode, choose **Measure across…** on the voltmeter or DMM to attach both leads to a two-terminal part. Check any branches before disconnecting multiple leads.
- Select Nano or Pico in the mounting window. Changing boards replaces the layout and supports Undo. These passive breakouts supply no power and run no firmware.
- The catalog contains 77 entries including 12 new presets using existing device models.
- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.8) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
