# VoltSpace 0.1.0-alpha.19 · Wire and label picking fixes

**[Скачать установщик Windows x64](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/VoltSpace-0.1.0-alpha.19-windows-x64-setup.exe)**

## Что нового

**Alpha 19** · 142 позиции каталога, 18 виртуальных приборов и 21 профиль монтажа.

[Смотреть трейлер · 32 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.16/VoltSpace-Alpha16-Trailer-RU.mp4)

- Кнопка «Подписи» скрывает названия деталей на плате. Метки щупов остаются видны.
- В 3D щелчок по перемычке, выводу или подписи не переносит щуп в постороннее гнездо под ними. Контакты самого проводника доступны для измерения.
- В 3D щелчок по корпусу детали больше не переносит щуп в скрытое гнездо. Голубое кольцо подскажет ближайшее свободное гнездо той же сети, если оно видно. Щёлкните по нему или поверните плату.
- В физическом монтаже выберите «Щупы · V DC». В 3D щёлкните по двум гнёздам для + и COM. Перетаскивайте мышью для поворота, меняйте масштаб колесом.
- В строке «Перенос» выберите «+» или «COM», чтобы перемещать один щуп. В режиме «Пара» следующий щелчок начнёт новую пару. Правая кнопка сбрасывает щупы.
- В 3D щелчок в зазоре платы или посередине между гнёздами оставит показание без изменений.

**Первая цепь с нуля** · [Видеоурок, 1 мин 35 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/voltspace-intro.mp4). В приложении откройте «Справка → Видеоурок». Кнопка «Собрать самому» открывает новую схему 2D.

1. Перетащите на поле источник постоянного напряжения 5 В и резистор 1 кОм. Оставьте промежуток между выводами.
2. Нажмите W и соедините плюс V1 с первым выводом R1. Ещё два раза выберите W и соедините минус V1 и второй вывод R1 с одной точкой GND.
3. Откройте «Инструменты → Измерительные приборы → Вольтметр». Выберите V DC, затем «Измерить на… → R1». Нажмите F5. На резисторе должно быть 5 В, ток через него составит 5 мА.

Запустите EXE, выберите язык и папку, нажмите «Установить». В комплекте редактор, собственный решатель, 142 позиции каталога, восемь проектов и руководство. В отдельном опыте с делителем выберите R2 = 1 кОм. Ожидаемое напряжение на выходе — 4,5 В. Вводный инструктаж можно повторить через «Справка».

Установка выполняется для текущего пользователя без прав администратора. Используйте отдельную пустую папку. Сохраните копии старых работ и откройте нужные .voltspace перетаскиванием в окно. Для проверки файла сравните SHA-256 с SHA256SUMS. Цифровой подписи нет.

## Windows x64

Download the setup EXE or extract the portable ZIP to a writable folder. Setup offers Russian and English, an optional shortcut and launch on completion. All standard features work offline with the native solver. Use an existing graphics driver supporting Vulkan or DirectX 12. Optional ngspice comparisons require a separately supplied trusted binary. No downloader is included.

**Alpha 19** · 142 catalog entries, 18 virtual instruments and 21 mounting profiles.

[Watch the trailer · Russian titles · 32 s](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.16/VoltSpace-Alpha16-Trailer-RU.mp4)

- Toggle **Labels** to hide component names on the board. Probe tags stay visible.
- In 3D, jumpers, leads and labels block clicks through to unrelated sockets. You can still probe the conductor’s own contacts.
- In 3D, clicking a component body leaves the probes in place. A cyan ring marks the nearest visible free socket on the same electrical net when available. Click that socket or rotate the board.
- Select **Probes · V DC** in Physical assembly. In 3D, click two sockets for + and COM. Drag to rotate and use the wheel to zoom.
- Under **Move**, select **+** or **COM** to move just that lead. **Pair** starts a new pair on the next click. Right-click to reset.
- Clicks in the board gap or halfway between sockets in 3D leave the measurement unchanged.

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.


- Open manual/index.html for offline help. Save important work outside the installation directory. The uninstaller removes bundled examples. Use Save As for your own copies.

This is a Windows preview. [Linux downloads from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1) remain available. No macOS build. No manufacturing or safety certification. The optional external solver lacks an OS memory quota. The unmaintained transitive dependency paste is tracked in KNOWN_ISSUES.md.

[Source code](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.19) · [Report a bug](https://github.com/denterion/VoltSpace/issues/new/choose) · [Private reports](https://github.com/denterion/VoltSpace/security/advisories/new)
