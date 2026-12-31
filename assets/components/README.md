# Библиотека компонентов VoltSpace

## Alpha 14 · резистивные датчики

| Код | Номинал | Учебная характеристика |
|---|---|---|
| vs.ntc-10k, vs.ntc-100k | 10 и 100 кОм при 25 °C | R = R25 exp[3950 (1/T − 1/298,15)], T в К |
| vs.ldr-20k, vs.ldr-100k | 20 и 100 кОм при 10 лк | R = R10 (E/10 лк)^(−0,7) |

Температура от −40 до 125 °C, освещённость от 1 до 10 000 лк. Кнопки дают четыре точки на каждой кривой. При ручном вводе сопротивления редактор вычисляет обратное значение в пределах диапазона. Коэффициенты выбраны для учебных примеров. Модели не привязаны к конкретному изделию. Прежние vs.thermistor и vs.photoresistor сохраняют статус Unavailable.

Alpha 12 добавляет четыре цифровых выхода. [Таблица разрешения и отключения](../../docs/DIGITAL.md).

Alpha 11 добавляет vs.pull-up, vs.pull-down, vs.open-source и vs.tristate-low. [Модели и опыт с общей шиной](../../docs/DIGITAL.md).

В Alpha 10 добавлены 22 комбинационных элемента, 5 резисторов, 3 конденсатора, 2 катушки, источник 1,8 В, повторитель напряжения и преобразователь напряжения в ток. Два последних используют VCVS и VCCS.

В Alpha 9 добавлены варианты LED и ИК-излучателя, батареи, токовые и синусоидальный источники, потенциометр, подстроечный резистор, конденсаторы, катушка и резистор 680 Ом. Модели источников идеальные. Цвет корпуса не служит измерением спектра.

Встроенный [каталог](catalog.json) содержит 142 позиции. Записи созданы для учебных экспериментов VoltSpace и распространяются по GPL-3.0-only. Номиналы, размеры, материалы и пределы иллюстративные. Они не подтверждают характеристики серийных изделий. Встроенные корпуса построены программно или используют собственную геометрию [axial.glb](../models/axial.glb).

В панели «Библиотека» введите название на русском или английском, ID или обозначение. Наведите мышь для просмотра документации. Полный текст доступен через «Описание» в предпросмотре и свойствах. В 3D перетащите строку на сцену. В 2D выберите два узла для двухполюсника. Для многовыводного корпуса щёлкните на свободном месте и соедините контакты инструментом W.

## Поиск и учебные модели

Укажите несколько слов или номинал, например `дроссель 2,2мГн`, `100 нФ`, `ceramic 100nF`. Фильтр DC оставляет элементы с поддерживаемой математической моделью рабочей точки. Он совместим с избранным. Успешный импорт сохраняет выбранную позицию по ID, если она осталась в каталоге. Установка детали при импорте отменяется.

В Alpha 2 добавлены шунт 0,1 Ом, нагрузка 100 Ом, керамический конденсатор 100 нФ, дроссель 2,2 мГн и два диода с порогами 0,7 и 0,3 В. Для диодов используется учебная формула `I = 10⁻¹⁰ U + max(0, U − Vf)/10`, единицы СИ. Это приближение не описывает ёмкость, температурный дрейф и пробой. Исходная модель диода Шокли сохранена.

## Добавление своего типа

1. Создайте папку `components` в рабочем каталоге приложения. При запуске через Run-VoltSpace.cmd это корень репозитория.
2. Скопируйте туда [r470.example.json](r470.example.json) и [axial.glb](../models/axial.glb). Чтобы использовать процедурный корпус без внешнего файла, удалите верхнее поле `asset` вместе с предшествующей запятой.
3. Откройте «Компоненты» → «Импорт из components/» или перезапустите приложение. Найдите `lab.r470`. Новые экземпляры получают снимок описания и геометрии, ранее размещённые сохраняют прежние данные.
4. Для нового типа измените ID, подписи, модель и параметры. После изменения файла повторите импорт. Папка перечитывается целиком. При ошибке сохраняется последняя успешно загруженная библиотека. Причина доступна в консоли. Пользователь отвечает за права на добавляемые модели.

### JSON v1

Один файл UTF-8 на компонент. Верхний объект содержит `version` со значением 1, обязательный объект `part` и необязательное имя файла `asset`. Неизвестные поля отклоняются. Ограничения составляют 64 КиБ на описание и 128 файлов .json в папке без обхода вложенных каталогов.

| Поле part | Содержание |
| --- | --- |
| id | Уникальная строка до 64 символов из a–z, цифр, точки, дефиса и подчёркивания. Префикс vs. зарезервирован |
| ru, en | Названия до 100 байт каждое |
| prefix | От 1 до 8 латинских букв для имени экземпляра |
| category | Passive, Source, Semiconductor, Electromechanical или Digital |
| pins | По порядку от 2 до 16 уникальных непустых подписей по 12 байт максимум. Порядок задаёт назначение контактов |
| nominal, unit | Номинал числом в базовых единицах и точная строка единицы из таблицы ниже. Модуль до 10¹⁵. Для контактов допустимы только 0 и 1 |
| model | Исполняемая модель из таблицы или Unavailable для визуального элемента |
| symbol | Короткое обозначение до 16 байт. Для многовыводных схем отображается в прямоугольном блоке |
| package | Axial, Trimmer, Film, Electrolytic, Coil, Disc, Supply, Battery, Diode, Led, Bridge, Transistor, Chip, Transformer, Relay, Lever, Button, Fuse, Motor, Solenoid, Bulb или Display |
| limits | Три положительных числа в порядке V, A, W. Инспектор проверяет модули показаний выбранного компонента |
| dimensions_mm, material | Габариты по трём осям в мм и описание материала. Масштаб корпуса в сцене условный |
| formula, doc_ru, doc_en | Формула и двуязычное пояснение. Формула справочная, её текст никогда не исполняется |
| source, license | Автор или источник данных и ресурсов, обозначение лицензии. Укажите действительное происхождение модели |

### GLB и glTF 2.0

Поддерживается геометрия одной статической треугольной примитивной сетки. Один буфер внутри GLB либо соседний `.bin` для `.gltf`. Координаты POSITION в формате FLOAT VEC3, обычные индексы U8/U16/U32 или неиндексированные треугольники. До 4096 вершин и 24576 индексов. Не более 4 МиБ на файл. Используйте простые имена файлов из латинских букв, цифр, точек, подчёркиваний и дефисов. Каталоги и сетевые URI запрещены. Ссылки на локальные ресурсы из файла проекта не разыменовываются.

Перед экспортом примените трансформации к вершинам и ориентируйте продольную ось вдоль Y. Импортёр центрирует сетку, нормирует размер, пересчитывает нормали и применяет материал VoltSpace. Текстуры, материалы glTF, преобразования узлов, анимация и скелеты не импортируются. Внешний корпус заменяет процедурный, включая его полосы. Для автоматической маркировки резистора используйте Axial без asset. Все данные размещённых экземпляров входят в ограничение 1 МиБ на проект.

## Расчёт

Модель DC доступна для 84 позиций. Для 58 остальных тип Unavailable блокирует аналоговый расчёт с перечислением проблемных элементов. Последняя колонка относится к DC. Все 55 типов категории Digital поддерживает отдельный [событийный решатель](../../docs/DIGITAL.md). После удаления таких элементов нажмите F5. Для добавления вычислительной модели расширяют контракт в `voltspace-circuit/src/model.rs`, штампы и токи в `voltspace-solver`, затем добавляют эталонные тесты. Название корпуса не определяет расчёт.

[Методы расчёта и порядок портов](../../docs/DC_MNA.md). Для Shockley допустим Vf от 0,05 до 3 В при 1 мА. Для Npn и Pnp номинал задаёт βF от 0,01 до 10⁶.

Первые два контакта задают измеряемую разность потенциалов. Для потенциометра ток измеряется на A, для SPDT в ветви COM–A. Мощность в этих случаях учитывает обе ветви. Для VCVS и VCCS третьим и четвёртым идут IN+ и IN−. Логика использует идеальный источник между Y и GND, далее входы A и B. Высокий вход начинается с половины номинального напряжения. Задержек и памяти нет. Расчёт состояний логики ограничен 32 итерациями. При отсутствии сходимости возвращается ошибка. Экспорт SPICE доступен для [подмножества моделей](../../docs/ANALYSIS.md). Для AcVoltage номинал задаёт пиковое напряжение синусоиды в Transient, в DC источник задаёт 0 В. Для AC задаётся отдельное возбуждение RMS.

Полосы резистора кодируют две значащие цифры, множитель и золотой допуск 5 % по [таблице Vishay](https://www.vishay.com/docs/49411/resistor_color_code_calculator.pdf). При невозможности точного представления полосы не рисуются. Допуск в расчёте не рандомизируется.

| ID | Компонент / Component | Контакты | Номинал | Модель DC |
| --- | --- | --- | --- | --- |
| vs.resistor | Резистор / Resistor | 1 2 | 1000 Ω | Resistor |
| vs.dc-voltage | Источник напряжения / DC voltage source | + - | 5 V | VoltageSource |
| vs.dc-current | Источник тока / Current source | OUT RET | 0.001 A | CurrentSource |
| vs.capacitor | Конденсатор / Capacitor | 1 2 | 1e-07 F | Capacitor |
| vs.led | Светодиод / LED | A K | 1.9 V | Led |
| vs.rheostat | Переменный резистор / Variable resistor | A W | 5000 Ω | Resistor |
| vs.potentiometer | Потенциометр / Potentiometer | A B W | 10000 Ω | Potentiometer |
| vs.electrolytic | Электролитический конденсатор / Electrolytic capacitor | + - | 0.00047 F | Capacitor |
| vs.inductor | Катушка индуктивности / Inductor | 1 2 | 0.001 H | Inductor |
| vs.thermistor | Термистор NTC / NTC thermistor | 1 2 | 10000 Ω | Unavailable |
| vs.photoresistor | Фоторезистор / Photoresistor | 1 2 | 20000 Ω | Unavailable |
| vs.ac-voltage | Источник переменного напряжения / AC voltage source | + - | 5 V | AcVoltage |
| vs.battery | Батарея / Battery | + - | 9 V | VoltageSource |
| vs.pulse | Генератор импульсов / Pulse generator | OUT GND | 5 V | Unavailable |
| vs.function | Функциональный генератор / Function generator | OUT GND | 1 V | Unavailable |
| vs.vcvs | Управляемый источник напряжения / Voltage-controlled voltage source | OUT+ OUT- IN+ IN- | 2 V/V | Vcvs |
| vs.vccs | Управляемый источник тока / Voltage-controlled current source | OUT+ OUT- IN+ IN- | 0.01 S | Vccs |
| vs.diode | Диод / Diode | A K | 0.7 V | Shockley |
| vs.zener | Стабилитрон / Zener diode | A K | 5.1 V | Unavailable |
| vs.bridge | Диодный мост / Bridge rectifier | + - AC1 AC2 | 0.7 V | Unavailable |
| vs.npn | Транзистор NPN / NPN transistor | C E B | 100 A/A | Npn |
| vs.pnp | Транзистор PNP / PNP transistor | C E B | 100 A/A | Pnp |
| vs.mosfet | Полевой транзистор MOSFET / N-channel MOSFET | D S G | 2 V | Unavailable |
| vs.opamp | Операционный усилитель / Operational amplifier | OUT V- IN+ IN- V+ | 100000 V/V | Unavailable |
| vs.transformer | Трансформатор / Transformer | P1 P2 S1 S2 | 2 1 | Unavailable |
| vs.relay | Реле / Relay | A1 A2 COM NO NC | 5 V | CoilRelay |
| vs.ideal-switch | Идеальный ключ / Ideal switch | A B | 0 0/1 | IdealSwitch |
| vs.switch | Выключатель / Switch | A B | 0 0/1 | Switch |
| vs.spdt | Переключатель / Changeover switch | COM A B | 0 0/1 | Spdt |
| vs.button | Кнопка / Push button | COM NO | 0 0/1 | Switch |
| vs.fuse | Предохранитель / Fuse | 1 2 | 0.2065 Ω · 0.5 A | Resistor + [I²t](../../docs/THERMAL.md) |
| vs.motor | Электродвигатель / DC motor | + - | 6 V | DcMotor |
| vs.solenoid | Соленоид / Solenoid | A1 A2 | 12 V | Unavailable |
| vs.lamp | Лампа накаливания / Incandescent lamp | 1 2 | 6 V | HotLamp |
| vs.and | Логический AND / AND gate | Y GND A B | 5 V | And |
| vs.or | Логический OR / OR gate | Y GND A B | 5 V | Or |
| vs.not | Логический NOT / NOT gate | Y GND A | 5 V | Not |
| vs.nand | Логический NAND / NAND gate | Y GND A B | 5 V | Nand |
| vs.nor | Логический NOR / NOR gate | Y GND A B | 5 V | Nor |
| vs.xor | Логический XOR / XOR gate | Y GND A B | 5 V | Xor |
| vs.d-flipflop | D-триггер / D flip-flop | Q GND D CLK /Q | 5 V | Unavailable |
| vs.jk-flipflop | JK-триггер / JK flip-flop | Q GND J K CLK /Q | 5 V | Unavailable |
| vs.rs-latch | RS-триггер / SR latch | Q GND S R /Q | 5 V | Unavailable |
| vs.clock | Тактовый генератор / Clock generator | Y GND | 1000 Hz | Unavailable |
| vs.logic-indicator | Логический индикатор / Logic indicator | IN GND | 2.5 V | Indicator |
| vs.seven-segment | Семисегментный индикатор / Seven-segment display | A K B C D E F G DP | 1.9 V | Unavailable |
| vs.xnor | Эквивалентность / Equivalence | Y GND A B | 5 V | Unavailable |
| vs.mux | Мультиплексор 2:1 / Multiplexer 2:1 | Y GND A B S | 5 V | Unavailable |
| vs.demux | Демультиплексор 1:2 / Demultiplexer 1:2 | Y0 GND Y1 D S | 5 V | Unavailable |
| vs.decoder | Дешифратор 2:4 / Decoder 2:4 | Y0 GND Y1 A0 Y2 A1 Y3 | 5 V | Unavailable |
| vs.encoder | Шифратор 4:2 / Encoder 4:2 | Y0 GND Y1 I0 VALID I1 I2 I3 | 5 V | Unavailable |
| vs.adder | Полный сумматор / Full adder | SUM GND COUT A B CIN | 5 V | Unavailable |
| vs.tristate | Буфер с тремя состояниями / Tri-state buffer | Y GND D EN | 5 V | Unavailable |
| vs.hex | Дешифратор HEX → 7 / HEX to seven segments | A GND B D0 C D1 D D2 E D3 F G | 5 V | Unavailable |
| vs.t-flipflop | T-триггер / T flip-flop | Q GND T CLK /Q RST | 5 V | Unavailable |
| vs.register | Регистр 4 бита / 4-bit register | Q0 GND Q1 D0 Q2 D1 Q3 D2 CLK D3 | 5 V | Unavailable |
| vs.counter | Счётчик 4 бита / 4-bit counter | Q0 GND Q1 RST Q2 EN Q3 CLK | 5 V | Unavailable |
| vs.ram | ОЗУ 4 × 4 / RAM 4 × 4 | Q0 GND Q1 A0 Q2 A1 Q3 D0 WE D1 OE D2 CLK D3 | 5 V | Unavailable |
| vs.logic-input | Логический вход / Logic input | Y GND | 1 code | Unavailable |
| vs.shunt | Измерительный шунт / Current shunt | 1 2 | 0.1 Ω | Resistor |
| vs.load | Нагрузочный резистор / Power resistor | 1 2 | 100 Ω | Resistor |
| vs.ceramic | Керамический конденсатор / Ceramic capacitor | 1 2 | 1e-07 F | Capacitor |
| vs.choke | Фильтрующий дроссель / Filter choke | 1 2 | 0.0022 H | Inductor |
| vs.diode-pwl | Диод с порогом / Piecewise diode | A K | 0.7 V | Diode |
| vs.schottky | Диод Шоттки / Schottky diode | A K | 0.3 V | Diode |
