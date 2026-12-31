# План развития

## Alpha 15

Пара щупов сохраняется вместе с проектом. Далее планируются измерения в 3D и поддержка нескольких пар щупов.

## Alpha 14

Готовы два опыта с датчиками, четыре варианта статических характеристик и измерение напряжения щупами на плате. Следующие задачи — сохранение точек измерения, проверка нелинейных кривых по измеренным данным и поддержка щупов в 3D.

## Alpha 13

Подсветка проходит через перемычки, проверка монтажа переведена на русский, появился практикум об устранении обрыва. Далее нужны выбор конкретного обрыва из списка, поиск пути через несколько перемычек и проверка масштабирования Windows 125–200%.

## Alpha 12

Добавлены три монтажных профиля и опыт с обрывом шины. Далее планируются подсветка всего выбранного сегмента, локализация сообщений OPEN и SHORT, проверка на Windows с масштабом 125–200% и проверка монтажа на Linux.

## Alpha 11

Реализованы разрезы медных полос, цифровые подтяжки и два опыта с редактируемыми схемами. Далее нужны проверки монтажа на масштабах Windows 125–200%, модель времени нарастания сигнала с учётом ёмкости шины и проверка переноса проектов на Linux.

## Alpha 10

Добавлены профили ESP32, Mega и Pi 26, монтажные платы, измерения по записи и цифровые элементы. Далее — разрезы медных полос, поддержка подтяжек в цифровом анализаторе и контроль уровней GPIO.

## Alpha 9

Выпущены учебные адаптеры Uno R3 и Pi 40, урок по подключению вольтметра, наборные дроби и значки. Далее — проверка допустимых уровней GPIO и пошаговый контроль сборки ученика.

## Alpha 8

Добавлены учебные адаптеры Nano и Pico, видеоурок, цепочки проводов и парное подключение щупов. Далее — проверка уровней GPIO, отдельные профили Uno и Raspberry Pi с 40-контактным разъёмом.

## Public alpha

Alpha 7 discovers recovery snapshots in the background and prioritizes recently modified files. Next checks include interrupted writes, slow disks and dense layouts with buses.

Alpha 6 extends background loading to individual archives and adds multi-file drag and drop.

Alpha 5 reopens saved tabs on a background worker with progress and cancellation.

Alpha 4 for Windows adds opt-in tab restoration and wire spacing on 2D sheets.

Alpha 3 brings wire previews, obstacle routing and more reliable instrument readings to Windows. Bevy still uses wgpu 30. The shader tests also check wgpu 31. A change to the runtime backend will require a compatible Bevy version and graphical regression checks.

Alpha 2 adds a bilingual Windows offline installer with a 1.5 GB installation budget, a first-run voltage divider experiment and six additional teaching components. Next checks include a clean offline Windows VM, installation under different display scaling settings and a Linux package for the updated catalog.

0.1.0-alpha.1 is a preview for reproducible experiments. The next milestones are native Linux and Windows installation coverage, keyboard navigation, validation of switching events and nonlinear bias points, and independent review of lesson content. A stable release requires cross-platform regression coverage, migration and recovery tests on representative user projects, documented accuracy bounds and review of outstanding dependency and process isolation risks.

## Проверенное состояние 0.1

Подтверждённые сценарии и область их применимости перечислены в [матрице проверки](VERIFICATION.md). 2D и 3D используют одну топологию. Отдельно проверены автосохранение и восстановление документа, контактные группы макетных плат, 20 учебных работ по три варианта и 12 схем с приборами. Это покрытие конкретных сценариев. [Ограничения](LIMITATIONS.md) сохраняются.

Последнее изменение ускорило AC-развёртку за счёт однократной подготовки рабочей точки и линеаризации. Добавлены проверки устойчивости комплексного деления и сравнения переходных кривых с ngspice. Пропущенные внешние тесты видны в сводке Cargo. Окно анализа проверяет наличие источника и показывает единицы возбуждения.

## Следующие задачи

После Alpha 2 исправлены вычисления RMS, обработка недопустимых записей и измерения между отсчётами. FFT перенесена в фоновый захват. Проверены частотомер при детерминированной помехе и формирование CSV по кликам в egui. Следующий этап для приборов — проверить фазу при джиттере, запись CSV в каталог с ограничениями доступа и время кадра при нескольких анализаторах.

1. **Редактор** — для отдельных проводов реализованы предпросмотр при наведении на вывод, обход символов и контактов, учёт обозначений и номиналов. После Alpha 3 добавлен обход меток узлов и разделение параллельных участков. Стартовый экран позволяет повторно открыть сохранённые вкладки в фоне с отменой через Esc. Далее нужны проверка плотных схем с шинами, системный выбор файла, проверка восстановления при прерванной записи и проверка клавиатурной доступности.
2. **Численное ядро** — оценка обусловленности, профилирование символического разложения, проверка нелинейного AC на дополнительных рабочих точках, сравнение при коммутации и расширение диалекта SPICE.
3. **Динамика** — многоканальные записи, сохранение трасс на диск, обработка идеализированных импульсов при коммутации.
4. **Нелинейные элементы и AC** — верификация MOSFET, температурные параметры диодов, частотно-зависимые паразитные параметры.
5. **Физика и обучение** — измеренные тепловые профили, дополнительные геометрии, независимая техническая и педагогическая экспертиза материалов.
6. **Доставка** — испытания драйверов Windows и Linux, комплект лицензий, доступные сборки и затем проверка macOS.
7. **Изоляция** — системные квоты памяти внешнего процесса, измерение пиковых ресурсов, длительный fuzzing парсеров.
