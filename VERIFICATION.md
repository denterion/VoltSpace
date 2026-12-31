# VoltSpace · проверка реализации 0.1.0-alpha.19

## Alpha 19 · перемычки, выводы и подписи

Windows x64 GNU, release. Прошли 205 тестов, включая расширенный сценарий egui и сравнения с ngspice. Форматирование и Clippy с запретом предупреждений прошли.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Щелчок по изгибу перемычки, выводу и собственному контакту | VERIFIED | rotated_board_probe_clicks | координаты совпадают точно | делитель NTC при повороте 90° |
| Щелчок по подписи R1 с последующим скрытием | VERIFIED | rotated_board_probe_clicks | после скрытия выбрано (11, 4) | флаг видимости переключается в тесте напрямую |
| Отмена действий в окне монтажа | VERIFIED | meter_follows_sensor_controls_and_history, split_rail_pointer_removes_and_restores_supply | проект и плата совпадают с исходными | фиксированные координаты интерфейса |

В Alpha 18 щелчок по перемычке перемещал COM из (20, 8) в (7, 1). После исправления пара щупов сохраняется. Расположение кнопок проверено на снимках приложения в 1280×720, 1920×1080 и 2560×1440.

## Alpha 18 · перекрытые гнёзда

Windows x64 GNU, release. Прошли 205 тестов, включая сравнения с ngspice. Форматирование и Clippy с запретом предупреждений прошли.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Защита от щелчка сквозь корпус | VERIFIED | rotated_board_probe_clicks | пара и кэш показания неизменны | egui, поворот 90°, R1 и NTC |
| Подбор точки той же сети | VERIFIED | probe_alternative_stays_on_net_and_skips_hidden_or_occupied_holes | точное совпадение координат | проверены занятые, скрытые и находящиеся вне окна гнёзда на делителе |
| Перекрытия многовыводными корпусами | IMPLEMENTED | проверено общее вычисление расстояния до сегмента | — | отдельного сценария с многовыводным корпусом нет |

На Alpha 17 тот же сценарий при щелчке по R1 перемещал COM из (20, 8) в (10, 6). Координаты даны в шагах сетки платы.

## Alpha 17 · установка щупов в 3D

Windows x64 GNU, release. Прошли 204 теста, включая сравнения с ngspice, проверка форматирования и Clippy с запретом предупреждений.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Выбор гнезда после поворота, масштабирования и сдвига | VERIFIED | rotated_board_probe_clicks | точное совпадение координат гнёзд | egui, поворот 90°, масштаб 1,4, без проверки перекрытий корпусом |
| Перенос одного щупа | VERIFIED | rotated_board_probe_clicks | второй контакт неизменен | режим задан в тесте напрямую |
| Сохранение пары | VERIFIED | board_probes_roundtrip_and_validation | менее 1e-10 В | сохранение проверяется отдельно от ввода мышью |

## Alpha 16 · физический монтаж и трейлер

Windows x64 GNU, профиль release. Прошли 203 теста рабочего пространства, включая сравнения с ngspice. Cargo audit проверил 578 зависимостей, предупреждение о paste 1.0.15 сохраняется.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Подписи щупов | VERIFIED | probe_tags_stay_separate_at_edges_and_in_reverse_order | геометрическая проверка | выбранные положения у краёв и в центре |
| Показания на повёрнутой плате | IMPLEMENTED | ui_capture --ntc --preview | визуальная проверка | установка контактов в плоском виде |
| Вращение левой кнопкой, сдвиг средней | IMPLEMENTED | проверка обработчиков ввода | — | без автоматизации жестов |
| Трейлер | VERIFIED | декодирование FFmpeg, просмотр кадров и прослушивание | 960 кадров за 32 с | съёмка камеры и монтаж снимков приложения |

Для восьми сцен получены снимки в 1280×720, 1920×1080 и 2560×1440. Для двух пролётов камеры записано по 120 кадров.

## Alpha 15 · сохранение щупов

Windows x64 GNU. После исправления обработки текстур в тестовом кадре прошли 202 теста workspace, включая четыре проверки с ngspice. После дополнительной проверки пустой платы повторно пройдены все 97 тестов редактора. Пройдены форматирование, Clippy для всех целей и возможностей с запретом предупреждений, сборки dev и release. В cargo audit по 578 зависимостям сохраняется предупреждение о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Пара щупов, полярность и вход 10 МОм | VERIFIED | board_probes_roundtrip_and_validation | менее 1e-10 В относительно −5/2,001 В | окно egui, делитель NTC при 25 °C |
| Проверка при открытии | VERIFIED | board_probes_roundtrip_and_validation | отклонены недопустимые точки и пара без платы | старые файлы без поля допустимы |

Проверены portable ZIP, установка без загрузок, ярлыки, запуск, выход и сохранность проекта. Установленное приложение занимает 94 280 801 байт. Чистая виртуальная машина, Linux и macOS локально не проверены.

## Alpha 14 · датчики и щупы

Windows x64 GNU. Пройден 201 тест workspace, включая четыре проверки с ngspice. Пройдены cargo fmt, Clippy для всех целей и возможностей с запретом предупреждений, сборки dev и release. Cargo audit проверил 578 зависимостей. Остаётся предупреждение о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Четыре кривые датчиков | VERIFIED | curves_and_bounds | обратное преобразование менее 1e-8 °C или лк | статические учебные коэффициенты |
| Делители и сохранение | VERIFIED | sensor_dividers_and_meter_loading | менее 1e-10 В относительно формулы делителя | два опыта, идеальный вход и 10 МОм |
| Установка щупов, смена температуры, отмена | VERIFIED | meter_on_breadboard_uses_clicked_contacts, meter_follows_sensor_controls_and_history | менее 1e-10 В | сценарии 1280×720 |
| Интерфейс | PARTIAL | ui_capture, ntc, ldr, repair, breadboard, esp32, strip | 18 снимков | три разрешения от 1280×720 до 2560×1440 |

Проверены portable ZIP, установка без загрузок, ярлыки, запуск, выход и сохранность проекта. Установлено 94 272 467 байт. Чистая виртуальная машина, Linux и macOS локально не проверены.

## Alpha 13 · помощь при монтаже

Windows x64 GNU. Пройдены 197 тестов workspace, включая четыре проверки с ngspice. Пройдены cargo fmt, Clippy для всех целей и возможностей с запретом предупреждений, сборки dev и release. Cargo audit проверил 578 зависимостей. Сохраняется предупреждение о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Связность через перемычки | VERIFIED | jumper_paths_ignore_crossings_and_follow_cuts | 40 контактов до восстановления меди и 64 после | полосовая плата |
| Подбор точек | VERIFIED | repair_hints_separate_physical_and_schematic_nets | 27 свободных целей, 25 контактов источника | один обрыв на Split830 |
| Отмена, подсказка и выбор мышью | VERIFIED | repair_pointer_skips_occupied_and_restores_power | менее 1e-10 В при 6 В | учебный делитель при 1280×720 |
| Язык диагностики | VERIFIED | diagnostic_language_preserves_labels | точное совпадение | OPEN, SHORT, ISLAND и неизвестный код |
| Интерфейс | PARTIAL | ui_capture, repair, rails, breadboard, strip, esp32, mount3d | 18 снимков | три разрешения от 1280×720 до 2560×1440, не все маршруты |

Проверены portable ZIP, установка без загрузок, ярлыки, запуск, выход и сохранность проекта. Установлено 94 229 830 байт. Чистая виртуальная машина, Linux и macOS локально не проверены.

## Alpha 12 · раздельные шины питания

Windows x64 GNU. Пройдены 192 теста workspace, включая четыре проверки с ngspice. После добавления сценария мыши отдельно прошли оба теста split_rail. Пройдены cargo fmt, Clippy для всех целей и возможностей с запретом предупреждений, сборки dev и release. Cargo audit проверил 578 зависимостей. Предупреждение о прекращении поддержки paste 1.0.15 сохраняется.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Контакты и сериализация | VERIFIED | segmented_and_bare_boards | совпали 300, 630 и 830 контактов и восемь групп по 25 на Split830 | учебные профили |
| Обрыв и восстановление питания | VERIFIED | split_rail_bridge_controls_divider | менее 1e-10 В при 6, 0 и 6 В | удаление положительной перемычки |
| Снятие и отмена мышью | VERIFIED | split_rail_pointer_removes_and_restores_supply | совпадение платы | 1280×720 |
| Четыре цифровых выхода | VERIFIED | enabled_inverters_and_single_sided_outputs, expanded_logic_catalog_drives_real_nets | точные дискретные уровни | без аналоговых фронтов |
| Интерфейс | PARTIAL | ui_capture, rails, breadboard, strip, pull | 12 снимков | три разрешения от 1280×720 до 2560×1440, не все маршруты |

Проверены содержимое portable ZIP, установка без загрузок, ярлыки, запуск, выход и сохранность проекта. Установлено 94 159 054 байта. Чистая виртуальная машина, Linux и macOS локально не проверены.

## Alpha 11 · разрезы и подтяжки

Windows x64 GNU. Пройдено 189 тестов workspace, включая четыре проверки с ngspice. Пройдены форматирование, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit проверил 578 зависимостей. Одно предупреждение о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Разрез, сериализация и история | VERIFIED | strip_cut_roundtrip_and_history | менее 1e-10 В при 6 и 9 В | один делитель |
| Разрезы мышью и проверка границ | VERIFIED | strip_pointer_restores_and_cuts_copper, strip_segments_and_invalid_gaps | точное совпадение | щелчки при 1280×720 |
| Общая шина | VERIFIED | weak_pulls_yield_to_active_outputs_and_preserve_conflicts | точное совпадение уровней | без RC |
| Управляемые выходы | VERIFIED | active_low_enable_and_open_source | дискретные уровни | цифровой анализатор |
| Графический интерфейс | PARTIAL | ui_capture, 8 сцен при 1280×720, 1920×1080 и 2560×1440 | проверка кадров | не все маршруты и масштабы DPI |

Проверены содержимое portable ZIP, установка без загрузок, ярлыки, запуск, выход и сохранность проекта. Чистая виртуальная машина, Linux и macOS локально не проверены.

## Alpha 10 · монтаж, измерения и цифровые схемы

Windows x64 GNU. Пройдено 184 теста без пропусков, включая четыре проверки с ngspice. Прошли cargo fmt --all --check, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit проверил 578 зависимостей, осталось предупреждение о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Делитель ESP32 | VERIFIED | esp32_physical_divider_matches_schematic | менее 10⁻¹⁰ В | 2,2 В по схеме и контактным группам, внешний источник, без АЦП |
| Десять новых плат | VERIFIED | expanded_boards_roundtrip_and_grouping | дискретно | Количество отверстий, связи, выбранные псевдонимы, запись и чтение. Геометрия учебная |
| 18 приборов | VERIFIED | all_instrument_reference_circuits | допуск 10⁻⁸ + 2·10⁻⁶ от модуля эталона | Только проверяемые числа эталонных цепей |
| Итоговые CSV и показания | IMPLEMENTED | csv_preserves_missing_readings_and_spectrum_units, signal_meters_handle_offset_threshold_and_missing_data | отдельные точные примеры | Нулевая RMS не даёт конечного dBV или пик-фактора |
| 22 цифровых элемента | VERIFIED | wide_gates_and_arithmetic_exhaustive, expanded_logic_catalog_drives_real_nets, catalog_pin_contracts | дискретно | Двоичные таблицы подключены к событийной модели, отдельные комбинации X и Z. Каталог проверяется партиями в пределах 256 узлов |
| 130 позиций | VERIFIED | complete_catalog_roundtrip_and_blocking | точное равенство | 2 группы по 65. Проверка сериализации не гарантирует точность физической модели |
| Окна и сцены | IMPLEMENTED | ui_capture, both_languages_at_three_sizes | 75 PNG с проверкой размеров | Автоматическая проверка отрисовки и выборочный визуальный просмотр, без полного ручного обхода меню |
| Windows x64 | VERIFIED | packaging/test-windows.ps1 | 94 085 375 байт | Установка без сети, ярлыки, запуск, выход, удаление с сохранением тестового проекта. Linux и macOS локально не проверялись |

Сценарии ui_capture для 1280×720, 1920×1080 и 2560×1440 запускались в отдельных рабочих папках. Каждый флаг передаётся по одному.

--esp32, --rms, --start, --schematic, --split, --led, --breadboard, --pcb, --scope, --rlc, --logic-split, --thermal, --em, --school, --library, --flow, --map, --power, --state, --xray, --branches, --relay, --iso, --mount3d, --logic.

## Alpha 9 · первая цепь, обозначения и монтаж

Windows x64 GNU. Пройдено 179 тестов без пропусков, включая четыре проверки с ngspice. Прошли cargo fmt --all --check, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit предупреждает о прекращении поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Сборка первой цепи | VERIFIED | tutorial_wiring_solves_meter_and_load | менее 10⁻⁹ В и 10⁻¹⁰ А | 5 В на вольтметре, 5 мА через R1 |
| Урок RU/EN | IMPLEMENTED | tutorial_frames_and_captions, tutorial_opens_without_changing_the_active_project | 1140 кадров, 95 с | 8 снимков приложения с указателем и титрами. Без голоса. Полный ручной проход не проводился |
| Дроби и значки | IMPLEMENTED | fractions_cover_the_catalog_and_keep_units, equations_and_symbols_render_in_both_themes | дискретно | Проверка формирования графических примитивов в двух темах, без попиксельной проверки |
| Учебные платы | VERIFIED | breakout_aliases_and_missing_sockets, breakout_grouping_mount_and_roundtrip | дискретно | Контактные группы и исключения Uno, повторное открытие Pi 40. Без эмуляции GPIO |
| Каталог | VERIFIED | complete_catalog_roundtrip_and_blocking, part_search_accepts_units_and_multiple_words | точное равенство | 95 позиций в двух группах. Проверка сохранения и поиска, без сертификации номиналов |
| Windows x64 | VERIFIED | packaging/test-windows.ps1 | 93 983 049 байт | Установка без сети, запуск, выход, удаление с сохранением тестового проекта. Linux и macOS локально не проверялись |

## Alpha 8 · монтаж, измерения и обучение

Windows x64 GNU. Пройдено 175 тестов без пропусков, включая четыре проверки с ngspice. Прошли cargo fmt --all --check, Clippy со всеми целями и возможностями и запретом предупреждений, сборки dev и release. Cargo audit сообщает о неподдерживаемой зависимости paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Контакты Nano и Pico | VERIFIED | breakout_grouping_mount_and_roundtrip | дискретно | Только пассивные группы |
| Провода цепочкой | VERIFIED | wire_chain_keeps_last_pin_until_escape | дискретно | Проверка команд редактора |
| Замена щупов | VERIFIED | quick_probe_replaces_both_leads_without_shorting_the_load | дискретно | Тест соединений вольтметра |
| Видео | IMPLEMENTED | tutorial_frames_and_captions, tutorial_opens_without_changing_the_active_project | 720 кадров, 60 с | Отдельный MP4 декодирован, открытие в egui проверено на двух языках, ручная проверка каждого шага не проводилась |
| Сохранение 77 позиций | VERIFIED | complete_catalog_roundtrip_and_blocking | точное равенство | Две группы из-за предела в 256 узлов |
| Windows x64 | VERIFIED | packaging/test-windows.ps1 | 93 841 942 байта | Локальная установка и запуск, удаление с сохранением проекта. Проверено повторно после очистки debug. Linux и macOS локально не проверялись. |

## Alpha 7 · поиск аварийных снимков

Windows x64 GNU, 30 декабря 2026 года. Прошли 170 тестов без пропусков, включая четыре проверки с ngspice 41. Прошли форматирование, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit указал на прекращение поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Отбор по времени изменения | VERIFIED | recovery_lists_newest_64_by_mtime | Выбраны 64 последних файла из 66, порядок проверен точно | Разные отметки времени |
| Проверка содержимого | VERIFIED | recovery_filters_non_snapshots_and_flags_invalid_data | Один корректный, два нечитаемых снимка | Синтетические файлы и каталог |
| Обновление в фоне | VERIFIED | recovery_refresh_is_atomic_and_preserves_original | Оригинал совпадает побайтно, при ошибке открытия папки список сохранён | Задержка на медленном диске не измерялась |

Проверены ZIP и контрольные суммы, установка, ярлыки, запуск, закрытие, удаление и сохранность контрольного проекта. Установленные файлы заняли 91 345 010 байт. Ручная проверка меню восстановления и чистая виртуальная машина не проводились.

## Alpha 6 · открытие проектов и копий

Windows x64 GNU, 30 декабря 2026 года. Прошли 167 тестов без пропусков, включая четыре проверки с ngspice 41. Прошли форматирование, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit указал на прекращение поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Перетаскивание двух архивов | VERIFIED | drop_multiple_projects_as_independent_copies | До исправления добавлялась одна вкладка из двух, после добавляются обе. Оригиналы совпадают побайтно | Синтетический ввод egui, включая расширение в верхнем регистре |
| Отказ при превышении лимита | VERIFIED | oversized_drop_is_rejected_before_io | 11 файлов, 0 заданий | Один кадр ввода |
| Открытие резервной копии | VERIFIED | backup_opens_in_editor_without_replacing_dirty_tab | Обе вкладки требуют сохранения | Цикл кадров egui |
| Ошибка локального открытия | VERIFIED | failed_local_load_does_not_change_history | Список недавних файлов не меняется | Несуществующий файл |

Проверены целостность ZIP, соответствие исполняемого файла релизной сборке и примеров исходным архивам. Проверены установка, ярлыки, запуск, закрытие, удаление и сохранность контрольного проекта. Установленные файлы заняли 91 283 404 байта. Перетаскивание из Проводника вручную и чистая виртуальная машина не проверялись.

## Alpha 5 · фоновое открытие вкладок

Windows x64 GNU, 30 декабря 2026 года. Прошли 163 теста без пропусков, включая четыре проверки с ngspice 41. Прошли форматирование, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release. Cargo audit указал на прекращение поддержки paste 1.0.15.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Отмена через Esc и повторная попытка | VERIFIED | escape_discards_finished_batch_and_retry_works | После отмены добавлено 0 вкладок, после повтора 1 | Синтетический ввод egui после завершения чтения |
| Обработка ошибок и защита от повторного запуска | VERIFIED | failed_batch_keeps_start_and_session, previous_tabs_roundtrip_and_partial_recovery | Совпадение порядка, активного файла и состояния Stop | Нет измерения задержек ввода на медленном диске |

Проверены контрольные суммы, состав переносного ZIP, запуск и выход из установленной программы, ярлыки и сохранность тестового проекта после удаления. Установленные файлы заняли 91 283 981 байт. Установка в чистой виртуальной машине и ручная проверка отмены на медленном диске не проводились.

## Alpha 4 · повторное открытие проектов

Windows x64 GNU, 29 декабря 2026 года. Прошёл 161 тест без пропусков, включая четыре проверки с ngspice 41. Прошли проверка форматирования, Clippy со всеми целями и возможностями при запрете предупреждений, сборки dev и release и проверка ссылок. Cargo audit выдал одно предупреждение о прекращении поддержки paste 1.0.15.

Сценарий `packaging/test-windows.ps1` проверил отказ установки в занятую папку, установку в отдельную папку с кириллицей, ярлыки, запуск, закрытие, удаление приложения и сохранность контрольного проекта. Установленные файлы заняли 91 261 682 байта. Проверены CRC переносного ZIP, соответствие исполняемого файла релизной сборке и примеров исходным файлам. Проверка на чистой виртуальной машине и ручной проход по всем вкладкам не проводились.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Открытие группы файлов | VERIFIED | previous_tabs_roundtrip_and_partial_recovery | Порядок и имена сравниваются точно | Проверка команд редактора без перезапуска ОС |
| Лимит вкладок и проверка индекса | VERIFIED | previous_tabs_keep_active_file_at_limit, previous_tabs_reject_invalid_entries | До 10 имён, 4096 байт | Только локальные проекты |

## Alpha 4 · автотрассировка 2D

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Разделение проводов | VERIFIED | routing_separates_parallel_runs_without_joining_nets, routing_reserves_only_parallel_spans, crossing_is_insulated_until_explicitly_joined | Зазор ≥ 1 деления на тестовом участке, точное равенство проектов после отмены и повтора | Обычные провода, без шин |
| Обход имени узла | VERIFIED | routing_leaves_room_for_node_names | Нет пересечений с контрольным прямоугольником 1,3 × 1,3 деления | Проверка геометрии, без растеризации шрифта |

До исправления оба сценария с проводом от (−8, 10) до (8, 10) давали прямую линию без обхода. На плотных листах действуют [ограничения поиска](LIMITATIONS.md).

## Alpha 3

Локально на Windows x64 GNU прошли 155 тестов workspace без пропусков, включая четыре проверки с ngspice 41. Прошли `cargo fmt --all --check`, Clippy со всеми целями и возможностями при запрете предупреждений и релизная сборка. Проверка bundled_shaders_validate_with_wgpu_31 разбирает и валидирует board.wgsl и flow.wgsl через Naga. Рабочий графический стек Bevy использует wgpu 30.

Проверены установка в пустой каталог с кириллицей, отказ при непустом каталоге, ярлыки, запуск, выход, удаление и сохранность отдельного файла проекта. Размер установленных файлов в тесте составил 91 211 020 байт. Отдельно проверены целостность ZIP, наличие восьми примеров, запуск и выход переносной версии. Тест проводился на машине разработчика.

В Windows запущен `ui_capture --scope`. При 1280×720, 1920×1080 и 2560×1440 пройдены проверки размеров кадра, наличия проводников и цветных трасс. На кадре 1280×720 визуально проверены четыре канала, измерение 1000 Гц и Δt 2 мс. Перемещение курсоров мышью и нажатие CSV этим сценарием не проверяются.

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Обход символа в 2D | VERIFIED | wire_avoids_component_and_roundtrips_with_undo, routing_handles_fractional_pins_and_blocked_ends | Нет пересечений с прямоугольниками корпуса, имени и номинала на тестовом листе | Геометрия листа, дробные координаты, JSON, Undo/Redo. Размеры текста оценочные |
| Предпросмотр 2D | VERIFIED | hover_preview_matches_committed_wire, preview_follows_rotation_and_history_without_editing_the_sheet | Отклонение каждой вершины менее 0,1 точки egui | Ввод мыши при 1280×720, клик со смещением от центра вывода, изменение положения и поворота детали, Undo/Redo. Без проверки подсказки при заблокированном пути |
| Повторный обход | VERIFIED | reroute_is_explicit_for_manual_bends_and_preserves_a_blocked_route, crossing_is_insulated_until_explicitly_joined | Цепь и трассы 3D совпали до и после повторного обхода | Команды редактора, ручные изгибы, шина и заблокированный контакт. Клик по новой кнопке не автоматизирован |
| Частотомер и дребезг | VERIFIED | counter_rejects_chatter_at_midlevel, irregular_edges_do_not_define_a_frequency | 8 мс точно, разброс 3/3,5 с абсолютной ошибкой < 10⁻¹⁴ | Отдельные искусственные записи, дребезг внутри полосы |
| Неполные периоды с помехой | VERIFIED | counter_on_partial_cycles_with_high_frequency_interference | Ошибка < 2 Гц при 997 Гц | 1024 отсчёта, 100 квыб./с, 5 начальных фаз, синусоидальная помеха 38 кГц амплитудой 4% |
| Кнопки CSV | VERIFIED | csv_buttons_export_measured_values, csv_preserves_missing_readings_and_spectrum_units | В сводке ошибка < 0,01 Гц при 1 кГц | Клики egui до формирования текста, отдельные проверки спектра и пропусков. Файловая система не участвует |
| Постоянный сигнал | VERIFIED | constant_dc_has_no_ac_or_spectral_lines | AC RMS и все ненулевые частотные полосы равны нулю | 1024 отсчёта по 0,1 В |
| RMS и FFT меандра | VERIFIED | square_wave_is_scale_invariant | RMS совпал с амплитудой, относительная ошибка пика < 10⁻¹² | Синтетические входы 10⁻²⁰⁰, 10²⁰⁰ и 10³⁰⁸, проверяется обработка отсчётов отдельно от решателя |
| Курсоры | VERIFIED | cursors_interpolate_without_extrapolating | Δt 0,125 с и ΔV 1 В точно | Линейный участок, удержание уровня, обратный порядок и выход за границу |
| Запись и спектр | VERIFIED | trace_rejects_bad_rates_and_nonfinite_readings, nonfinite_sample_cannot_produce_a_period, twelve_reference_circuits | Спектр в записи совпал с прямым вычислением | Один эталонный спектр, время кадра не измерялось |

## Опубликованная Alpha 2

На Windows x64 GNU прошли 139 тестов workspace, включая сравнения с ngspice 41, форматирование, Clippy со всеми целями и возможностями, обычная и релизная сборки. Проверены повторный выбор элемента при обновлении библиотеки, поиск, вводный опыт с делителем и DC для новых моделей. Диоды используют кусочно-линейное приближение.

В обоих языках мастера проверены окно выбора папки и оценка размера. В автоматическом режиме проверены отказ при непустой папке, установка по пути с кириллицей и пробелами, ярлыки, запуск, удаление и сохранность отдельного пользовательского проекта. Сумма размеров установленных файлов в тесте составила 91 002 584 байта. Проверены целостность ZIP и наличие восьми проектов. Проверка на чистой Windows без сети и сборка Linux для этого выпуска не проводились.

## 0.1.0-alpha.1

Перед выпуском на Windows GNU прошли 135 тестов с ngspice 41, форматирование, Clippy со всеми целями и возможностями и сборка workspace. Тест `storage::tests::release_examples` открывает восемь архивов, запускает DC и переходные расчёты на применимых примерах, проверяет направление тока выпрямителя и выполнение протокола трансформатора. Для счётчика тест проверяет наличие модели, для теплового примера — включение теплового режима и решение DC. Эти проверки дополняют отдельные тесты цифрового и теплового решателей.

Выполнена локальная проверка 14 пакетов workspace. Основание для статуса — прочитанный код, выполненный тест и конкретное сравнение. Исторический [журнал проверок](docs/VERIFICATION.md) не использовался как свидетельство успешного прогона. Это внутренняя верификация ПО без метрологической аттестации.

**Исходно 115 тестов. После первого аудита прошли 126 тестов, после следующей серии исправлений — 134, без падений.** Windows x86_64 GNU, rustc 1.101.0, AMD Ryzen 7 7435HS, ngspice 41. До исправлений отдельно получены пять отказов новых тестов. [Разбор](KNOWN_ISSUES.md) · [границы применимости](LIMITATIONS.md) · [DC, 28 сравнений](docs/audit-dc.csv) · [ngspice, 24 сравнения анализов](docs/audit-ngspice.csv).

Повторная проверка охватила 51 тест voltspace-labs с ngspice 41. Без внешнего решателя прошли 47 тестов, ещё четыре получили статус ignored. В tests/mna.rs историческое имя analytical_and_spice осталось за аналитической частью. Внешние DC-сравнения выполняет ngspice_dc_cases.

В Windows запущен ui_capture --rlc при 1280×720, 1920×1080 и 2560×1440. На всех трёх снимках проверено отображение затухающей осциллограммы. Плавающее окно анализа частично перекрывает библиотеку, при 1920×1080 также закрывает подпись узла слева. Захват кадра не проверяет все действия мышью и клавиатурой.

VERIFIED означает успешную проверку в пределах указанного теста. IMPLEMENTED означает наличие реализации при недостаточном независимом покрытии. EXPERIMENTAL обозначает приближённую модель или исследовательский режим. PARTIAL означает покрытие части заявленного объёма. NOT IMPLEMENTED означает отсутствие рабочего пути в проверенном коде. Прочерк обозначает отсутствие численной метрики. Знак ≤ задаёт проверенный предел, остальные величины — наблюдавшиеся ошибки. Относительная ошибка вычисляется как модуль отклонения, делённый на модуль ненулевого эталона.

## Расчёты и физика

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| Сети, опорный узел, циклы, полярность | VERIFIED | net_identity_survives_cycles_and_order, floating_net_and_voltage_loops_rejected, current_injection_and_parallel_resistors | — | Явные соединения, идеальные проводники |
| Закон Ома | VERIFIED | analytical_and_spice, 5 В / 330 Ом | 0 А, 0 отн. | Одна рабочая точка плюс генеративная серия ниже |
| Последовательное и параллельное соединения | VERIFIED | analytical_and_spice | 8,67e−19 и 6,94e−18 А | Аналитика, с ngspice оба совпали |
| I и II законы Кирхгофа | VERIFIED | property_parallel_permutation_and_scaling, analytical_and_spice | до 4,61e−17 А и 0 В | 256 наборов × 2, отдельный последовательный контур |
| Баланс мощности | VERIFIED | тот же генеративный тест, filter_power_and_resonance | до 7,78e−16 Вт, комплексный остаток <1e−14 В·А | Знак по пассивному соглашению |
| Делитель, мост, Тевенин, Нортон | VERIFIED | analytical_and_spice | до 8,89e−16 В к аналитике | Конкретные нагрузки из tests/mna.rs |
| MNA, плотная и разреженная LU | VERIFIED | generated_series_networks, analytical_and_spice | см. DC CSV | faer, разреженный путь от 64 неизвестных при заполнении <20% |
| Диод, NPN, PNP | VERIFIED | analytical_and_spice, saturated_bjt_ports_and_polarity | к ngspice до 2,50e−7 В и 9,35e−10 А, у BJT 7,87e−6 отн. | Фиксированные IS, температура, ограниченные модели |
| Ньютон, ограничение шага, source/gmin stepping | VERIFIED | continuation_returns_unmodified_solution, impossible_reverse_bias_and_logic_cycle_are_rejected | на стенде diode остаток KCL 8,67e−18 А | 15 итераций, 7 с ограничением шага на этом стенде. Сходимость произвольной схемы не гарантируется |
| DC Sweep и Parameter Sweep | VERIFIED | compare_backends, sweep_values_and_limits | до 2,11e−7 В к ngspice | По две точки на схему |
| Комплексный AC, импеданс, Bode, RMS, P/Q/S, резонанс | VERIFIED | filter_power_and_resonance, ac_transient_and_nonzero_inductor_current | максимум 2,29e−16 В по 121 точке RC | 1 Гц…100 кГц, единичное RMS возбуждение, малый сигнал |
| Границы развёртки | VERIFIED | log_grid_preserves_bounds, unrepresentable_grid_rejected | точное равенство f64 на краях | Неразличимые точки отклоняются |
| RC, начальные 0,3 В, t = RC | VERIFIED | ac_transient_and_nonzero_inductor_current | Euler 4,277e−4 В (5,76e−4 отн.), трапеции 3,016e−5 В (4,06e−5 отн.) | Допуск шага 1e−5, см. ниже |
| RL, отрицательный начальный ток | VERIFIED | тот же тест | 0 А при старте, 8,105e−8 А через L/R (2,20e−5 отн.) | −10 мА, 100 Ом, 100 мГн |
| Коммутация, разряд и адаптация | VERIFIED | charge_discharge_rl_events_and_error, initial_conditions_and_ideal_switch | по всем отсчётам <0,003 и <0,0005 В либо 100 Ом × ΔI | Включая границу 1 мс |
| RLC / ngspice | VERIFIED | compare_backends | AC 8,33e−17 В, при 1 мс 1,524e−5 В, максимум 4,926e−4 В | 130 точек ngspice, линейная интерполяция native |
| Кривые RC, RL, диода | VERIFIED | compare_backends, trajectory_detects_interior_error | максимумы 1,195e−5, 1,195e−5 и 2,615e−7 В | По 111 точек, [условия](docs/ANALYSIS.md) |
| Повторное использование рабочей точки AC | VERIFIED | ac_sweep_matches_independent_points | Совпадение с отдельными расчётами | Проверены в том числе повторяющиеся частоты |
| Масштабирование комплексных отношений | VERIFIED | ac_ratios_remain_finite_under_common_scaling | Конечные значения при 1e−200, 1 и 1e200 | Не гарантирует обусловленность самой матрицы |
| Размерности | PARTIAL | circuit/model.rs, filter_power_and_resonance, all_protocols | — | Внутренние значения SI, преобразования мА и мс в заданиях, статической типизации единиц нет |
| Теплоёмкость и охлаждение | VERIFIED | field_and_heat_references, exponential_heating_and_cooling | 4,597e−4 K (2,91e−4 отн.) на новом стенде, охлаждение 9,71e−4 K на штатном | Постоянная мощность, линейный теплоотвод |
| Теплообмен и объёмный блок | EXPERIMENTAL | coupled_bodies_conserve_exchange, insulated_block_cosine_mode | 0,00285 K по разности температур, 1,73% по нормированной моде | Только блок 5×3×3 |
| Отказы, T-зависимость и предохранитель | EXPERIMENTAL | electrical_feedback_limits_and_latched_failure, fuse_pulse_opens_and_reset_restores | — | Порог I²t 0,215 А²·с у конкретного профиля, без натурного опыта |
| Точечный заряд, пластины, провод, виток, соленоид | VERIFIED | coulomb_plates_and_singularities, biot_savart_and_windings, openstax_12_5_opposing_loops | встречные витки 4,77e−12 Тл (8,27e−4 отн.) | Идеализированные источники, округлённый эталон |
| Электростатика и магнитостатика | VERIFIED | field_and_heat_references, fenics_polynomial_and_material_scaling, refinement_and_error_estimator | 3,60e−9 В по всей сетке, до 4,56e−9 Тл по компонентам B в центре | Квадрат, постоянная среда, Дирихле |
| Индукция, сердечник, трансформатор | EXPERIMENTAL | reciprocity_lenz_and_load, mna_flux_and_return_voltage | 7,18e−10 В по ЭДС к округлённому эталону | Линейное магнитное сопротивление, заданная связь |
| Цифровые уровни, задержки, логика, память | VERIFIED | gates_tables_and_resolution, routing_arithmetic_and_segments, storage_and_edges, ram_write_read_and_release, simultaneous_inputs_transport_and_conflict | дискретные сравнения | Событийная модель в нс |
| АЦП/ЦАП и нагрузка | EXPERIMENTAL | adc_gate_and_loaded_dac | — | Явные преобразователи, без общего непрерывного совместного решателя |
| FEM/FDTD, HDL, исполнение прошивок | NOT IMPLEMENTED | проверка physics/em и solver/digital | — | Наличие интерфейса решателя не подтверждает наличие метода |

## Приложение и обмен

| Функция | Статус | Тест | Погрешность | Ограничения |
|---|---|---|---|---|
| 2D, монтаж проводов, шины | VERIFIED | crossing_is_insulated_until_explicitly_joined, exports_and_bus_do_not_mutate_connectivity | — | Проверена топология, без сертификации символов |
| 3D, камера, группы, поворот, перемещение | VERIFIED | native_pointer_drop_move_route_edit_and_reopen, axes_preserve_other_coordinates_and_camera_focus, demo_selection_group_duplicate_rotate_delete | — | Сценарии мыши egui и модель сцены |
| Синхронизация, история, Undo/Redo | VERIFIED | sheet_and_scene_share_edits_but_not_positions, edits_are_atomic_and_undo_preserves_ids, split_pointer_drop_and_selection | — | Раздельная геометрия, общий UUID |
| Старт, клавиатура и модальные окна | VERIFIED | start_keyboard_modal_and_escape_preserve_edits, start_preview_opens_the_chosen_value_and_keeps_user_tabs | делитель 4,5 В с допуском 1e−10 В | Ввод событий egui, без автоматизации ОС |
| Локализация, темы и панели | PARTIAL | both_catalogues_are_complete, both_languages_at_three_sizes, dock_resize_detach_and_tab_switch | — | RU тёмная и EN светлая, без лингвистической вычитки всех ошибок |
| Bevy, WGSL, X-ray, тепловая карта и ток | IMPLEMENTED | rendering_never_changes_circuit_or_readings, all_seven_sections_have_labels_and_anchors, thermal_ramp_increases_in_luma_and_clamps | — | Визуализация качественная, скорость условная |
| Приборы, внутреннее сопротивление | VERIFIED | twelve_reference_circuits, dmm_modes_and_loading, phase_trigger_and_disconnected_probes | допуск 1e−8 + 2e−6 × модуль эталона в первом тесте | 12 схем, без аппаратной калибровки |
| Обработка сигналов | VERIFIED | nyquist_and_dc_are_not_doubled, invalid_sampling_period_is_not_a_measurement | 3 и 2 на DC и Найквисте, допуск амплитуды 1e−12 | Дискретная FFT с окном Ханна |
| Каталог, JSON, glTF и GLB | PARTIAL | complete_catalog_roundtrip_and_blocking, portable_import_and_invalid_assets, glb_geometry | — | Не все элементы имеют математическую модель |
| Сохранение, миграция, резервная копия, восстановление | VERIFIED | storage_archive_session_and_recovery, checked_backups, upgrade_is_transactional_and_invalid_routes_never_commit | — | Имитировано автосохранение, без отключения питания |
| SPICE, модели и внешняя программа | PARTIAL | safe_import_and_cancellation, model_syntax_is_not_repaired_silently, same_ground_probe, compare_backends | см. CSV | Только разрешённое подмножество |
| SVG, PNG, CSV, JSON, glTF | PARTIAL | exports_and_bus_do_not_mutate_connectivity, storage_archive_session_and_recovery, gltf_wireframe | — | Нет полного внешнего теста совместимости |
| Макетная плата, PCB и KiCad | PARTIAL | contacts_and_rails, crossing_and_clearance, mount_pointer_edit_jumper_and_footprint, kicad_overlay | — | Два слоя, ограниченная геометрия |
| Производственные Gerber, drill и BOM | NOT IMPLEMENTED | просмотр путей экспорта | — | Производственная пригодность не подтверждена |
| Laboratory и варианты | VERIFIED | all_protocols, replay_and_grading, laboratory_pointer_start_and_run | 20 работ × 3 варианта, часть проверок качественные | Без независимой педагогической экспертизы |
| Конструктор и отчёты | PARTIAL | laboratory_reports, storage_laboratory_logic_and_board | — | Контроль разметки, сигнатур и данных, без полной проверки PDF |
| Расширения Rust | IMPLEMENTED | explicit_and_checked | — | Только доверенная статическая сборка |
| WASM-песочница | NOT IMPLEMENTED | api/extensions.rs | — | Нет загрузчика исполняемых модулей проекта |
| Диагностика, отмена и фоновые задачи | VERIFIED | running_dc_replaces_stale_jobs_and_stops, safe_import_and_cancellation, paused_worker_advances_one_accepted_step | — | Отмена кооперативная |
| Повреждённые данные | PARTIAL | integrity_and_limits, mutation_fuzz_local_formats, storage_names | — | 2048 циклов с фиксированным seed, без покрытия libFuzzer |

## Внешние эталоны и воспроизведение

Для двух встречных витков получено 5,774771978 нТл при опубликованных 5,77 нТл в [OpenStax, University Physics II, 12.5](https://pressbooks.online.ucf.edu/osuniversityphysics2/chapter/magnetic-field-of-a-current-loop/). Для провода 1 А на расстоянии 1 м сравнение с [NIST CODATA](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) дало разницу 2,64e−17 Тл из-за приближения μ₀ = 4π·10⁻⁷. В задаче Пуассона использовано точное u = 1 + x² + 2y², −Δu = −6. Сторонний FEM-код не запускался. Для синусоидального решения при n = 8, 16, 32, 64 ошибка в центре составила 0,012951, 0,003219, 0,0008036 и 0,0002008. Отношение последних ошибок 4,00145 согласуется со вторым порядком.

При RC с источником 1 В использованы H = 1/(1+jωRC) и U(t) = 1 − 0,7 exp(−t/RC). Для тепловой проверки P = 0,025 Вт, Rth = 100 K/Вт, Cth = 0,1 Дж/K, шаг 0,01 с, через 10 с ожидается ΔT = 2,5(1 − exp(−1)) K. В DC CSV строки Ohm, Series, Parallel, KCL, NPN, PNP выражены в амперах, Power в ваттах, остальные в вольтах. Ошибки вычислены до форматирования. Критерий локальной ошибки интегратора не ограничивает глобальную ошибку тем же числом.

Установите VOLTSPACE_NGSPICE в абсолютный путь к доверенному консольному ngspice. Без переменной Cargo помечает четыре внешних теста как ignored. Использован [conda-forge ngspice-exe 41](https://api.anaconda.org/release/conda-forge/ngspice-exe/41), win-64 h295a5eb_0. Проверенный SHA-256 архива ca2c615fe7a397d37fa7f54e02f80074e77a547e98d0b5421b6cb0aafbed135a. Внешний бинарник в репозиторий не добавлен.

```powershell
if (!(Test-Path -LiteralPath $env:VOLTSPACE_NGSPICE -PathType Leaf)) { throw "ngspice required" }
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo build --workspace --locked --offline
cargo test --workspace --locked --offline --no-fail-fast -- --nocapture
cargo check --workspace --target x86_64-unknown-linux-gnu --locked --offline
cargo bench --locked --offline -p voltspace-labs --features profiling --bench performance -- ac_rc_cutoff
cargo build --offline --locked -p voltspace-app --example ui_capture
```

Команды завершились успешно. Предупреждение Cargo о criterion устранено переносом в dev-dependencies. См. [повторные замеры](PERFORMANCE.md). Новый Criterion-стенд проверяет комплексное напряжение на частоте среза перед замером. Получен интервал 8,5562…8,8658 мкс с оценкой 8,7022 мкс за вызов solve_ac, 15 выборок, один умеренный выброс сверху. Это время конкретного RC на данном CPU.

Пример ui_capture запускался из отдельных временных папок с аргументами --split, --scope, --school, --logic-split и --pcb. Получено 15 кадров Windows в 1280×720, 1920×1080 и 2560×1440. Автоматика проверяет размеры и видимость содержимого. Поведение проверяется отдельно событиями egui. [Новые тесты](tests/verification.rs) · [методика и ограничения](LIMITATIONS.md).
