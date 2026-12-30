# VoltSpace 0.1.0-alpha.11 · Stripboard cuts and digital pulls

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.11/VoltSpace-0.1.0-alpha.11-windows-x64-setup.exe)**

## Что нового

**Alpha 11** · 134 позиции каталога, 18 виртуальных приборов и 18 профилей монтажа.

- Откройте «Лаборатория → Полосовая плата · шунтирование R1». Нажмите «DC по монтажу» и проверьте напряжение на R2 (6 В). Инструментом «Разрез» щёлкните по красной отметке в третьем ряду между отверстиями 8 и 9. Повторите расчёт. Медь шунтирует R1, поэтому на R2 теперь 9 В. Ещё один щелчок вернёт разрез.
- Откройте «Лаборатория → Открытый сток и подтяжка». Сравните на диаграмме сигнал генератора 1 МГц и состояние шины. Выход притягивает линию к нулю или отпускает её. На свободной линии подтяжка устанавливает единицу.
- В каталог также добавлены подтяжка к нулю, выход с открытым истоком и трёхстабильный буфер с активным низким разрешением. Подтяжки моделируют только логические уровни. Для проектов с разрезами нужна Alpha 11 или новее.

**Первая цепь с нуля** · [Видеоурок, 1 мин 35 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.11/voltspace-intro.mp4). В приложении откройте «Справка → Видеоурок». Кнопка «Собрать самому» открывает новую схему 2D.

1. Перетащите на поле источник постоянного напряжения 5 В и резистор 1 кОм. Оставьте промежуток между выводами.
2. Нажмите W и соедините плюс V1 с первым выводом R1. Ещё два раза выберите W и соедините минус V1 и второй вывод R1 с одной точкой GND.
3. Откройте «Инструменты → Измерительные приборы → Вольтметр». Выберите V DC, затем «Измерить на… → R1». Нажмите F5. На резисторе должно быть 5 В, ток через него составит 5 мА.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 134 позиции каталога, восемь проектов и руководство. В отдельном опыте с делителем выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

**Alpha 11** · 134 catalog entries, 18 virtual instruments and 18 mounting profiles.

- Open **Laboratory → Stripboard · resistor bypass**. Run **Assembly DC** and check R2 (6 V). Use **Cut** on the red gap in row 3 between holes 8 and 9. Run the check again. Continuous copper bypasses R1 and R2 now reads 9 V. Click the gap again to restore the cut.
- Open **Laboratory → Open drain and pull-up**. Compare the 1 MHz clock and bus traces. The driver pulls low or releases the bus. A weak pull-up sets the released bus high.
- The catalog also includes a pull-down, an open-source output and a tri-state buffer with active-low enable. Pulls model logic strength only. Projects with strip cuts require Alpha 11 or later.

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.11/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.


- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.11) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
