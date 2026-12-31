# VoltSpace 0.1.0-alpha.15 · Saved DC probes

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.15/VoltSpace-0.1.0-alpha.15-windows-x64-setup.exe)**

## Что нового

**Alpha 15** · 142 позиции каталога, 18 виртуальных приборов и 21 профиль монтажа.

- Установите оба щупа и сохраните проект .voltspace. После открытия выберите «Лаборатория → Физический монтаж». Напряжение пересчитается с сохранённой полярностью и режимом входа. Для проекта со щупами нужна Alpha 15 или новее.
- Откройте «Лаборатория → NTC · температура и напряжение». Щупы уже стоят на плате. При 25 °C идеальный вольтметр показывает 2,500000 В. Выберите вход 10 МОм и сравните с 2,498751 В. Переключите температуру на 50 °C.
- В опыте «LDR · свет и напряжение» меняйте освещённость от 1 до 1000 лк. Сопротивление датчика и напряжение на нём уменьшаются при усилении света.
- Для своей платы выберите «Щупы · V DC». Щёлкните сначала по плюсовой точке, затем по COM. «Поменять ±» меняет полярность, правая кнопка мыши снимает щупы.

**Первая цепь с нуля** · [Видеоурок, 1 мин 35 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.15/voltspace-intro.mp4). В приложении откройте «Справка → Видеоурок». Кнопка «Собрать самому» открывает новую схему 2D.

1. Перетащите на поле источник постоянного напряжения 5 В и резистор 1 кОм. Оставьте промежуток между выводами.
2. Нажмите W и соедините плюс V1 с первым выводом R1. Ещё два раза выберите W и соедините минус V1 и второй вывод R1 с одной точкой GND.
3. Откройте «Инструменты → Измерительные приборы → Вольтметр». Выберите V DC, затем «Измерить на… → R1». Нажмите F5. На резисторе должно быть 5 В, ток через него составит 5 мА.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 142 позиции каталога, восемь проектов и руководство. В отдельном опыте с делителем выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

**Alpha 15** · 142 catalog entries, 18 virtual instruments and 21 mounting profiles.

- Save a complete DC probe pair in a .voltspace project. After reopening, choose **Laboratory → Physical assembly** to recalculate the voltage using the saved polarity and input mode. Projects containing probes require Alpha 15 or later.
- Open **Laboratory → NTC · temperature and voltage**. At 25 °C the ideal probes read 2.500000 V. Select 10 MΩ to see the loaded voltage of 2.498751 V. Try 50 °C.
- Open **Laboratory → LDR · light and voltage** and increase illuminance from 1 to 1000 lx. Both resistance and voltage across the sensor decrease.
- On a socket board select **Probes · V DC**. Click the positive contact and then COM. Use **Swap ±** to reverse polarity or right-click to clear both probes.

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.15/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.


- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.15) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
