# VoltSpace 0.1.0-alpha.13 · Guided jumper repair

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.13/VoltSpace-0.1.0-alpha.13-windows-x64-setup.exe)**

## Что нового

**Alpha 13** · 138 позиций каталога, 18 виртуальных приборов и 21 профиль монтажа.

- Откройте «Лаборатория → Практикум · восстановить питание». Нажмите «DC по монтажу». На R2 должно быть 0 В. Справа в основном окне виден расчёт принципиальной схемы, где питание исправно.
- Начало перемычки уже выбрано. Кольца показывают соединённые контакты, квадраты отмечают свободные гнёзда для устранения обрыва. Щёлкните по первому квадрату справа от разрыва верхней красной шины, в столбце 31. Повторите «DC по монтажу». На R2 должно быть 6 В.
- В собственном проекте нажмите «Подсказать перемычку» под списком компонентов при обнаружении обрыва. Правая кнопка мыши отменяет выбор. Предупреждение о разных сетях позволяет продолжить эксперимент.

**Первая цепь с нуля** · [Видеоурок, 1 мин 35 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.13/voltspace-intro.mp4). В приложении откройте «Справка → Видеоурок». Кнопка «Собрать самому» открывает новую схему 2D.

1. Перетащите на поле источник постоянного напряжения 5 В и резистор 1 кОм. Оставьте промежуток между выводами.
2. Нажмите W и соедините плюс V1 с первым выводом R1. Ещё два раза выберите W и соедините минус V1 и второй вывод R1 с одной точкой GND.
3. Откройте «Инструменты → Измерительные приборы → Вольтметр». Выберите V DC, затем «Измерить на… → R1». Нажмите F5. На резисторе должно быть 5 В, ток через него составит 5 мА.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 138 позиций каталога, восемь проектов и руководство. В отдельном опыте с делителем выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

**Alpha 13** · 138 catalog entries, 18 virtual instruments and 21 mounting profiles.

- Open **Laboratory → Repair a broken supply rail**. Run **Assembly DC**. Expect 0 V across R2. The main window still shows the intact schematic.
- The jumper start is selected. Rings show connected sockets. Squares show free targets for repairing the open. Click the first square to the right of the gap on the top red rail (column 31). Run Assembly DC again and check for 6 V across R2.
- In your own project choose **Suggest jumper** below the component list when the board reports an open. Right-click to cancel. A schematic mismatch warning still allows intentional experiments.

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.13/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.


- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.13) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
