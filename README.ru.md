![VoltSpace — Open Source 2D/3D Circuit Simulator. See electricity. Understand physics.](assets/branding/banner.svg)

**Первая цепь с нуля** · [Видеоурок, 1 мин 35 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.18/voltspace-intro.mp4). В приложении откройте «Справка → Видеоурок». Кнопка «Собрать самому» открывает новую схему 2D.

1. Перетащите на поле источник постоянного напряжения 5 В и резистор 1 кОм. Оставьте промежуток между выводами.
2. Нажмите W и соедините плюс V1 с первым выводом R1. Ещё два раза выберите W и соедините минус V1 и второй вывод R1 с одной точкой GND.
3. Откройте «Инструменты → Измерительные приборы → Вольтметр». Выберите V DC, затем «Измерить на… → R1». Нажмите F5. На резисторе должно быть 5 В, ток через него составит 5 мА.

**Alpha 18** · 142 позиции каталога, 18 виртуальных приборов и 21 профиль монтажа.

[Смотреть трейлер · 32 с](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.16/VoltSpace-Alpha16-Trailer-RU.mp4)

- В 3D щелчок по корпусу детали больше не переносит щуп в скрытое гнездо. Голубое кольцо подскажет ближайшее свободное гнездо той же сети, если оно видно. Щёлкните по нему или поверните плату.
- В физическом монтаже выберите «Щупы · V DC». В 3D щёлкните по двум гнёздам для + и COM. Перетаскивайте мышью для поворота, меняйте масштаб колесом.
- В строке «Перенос» выберите «+» или «COM», чтобы перемещать один щуп. В режиме «Пара» следующий щелчок начнёт новую пару. Правая кнопка сбрасывает щупы.
- В 3D щелчок в зазоре платы или посередине между гнёздами оставит показание без изменений.

**Соберите электрическую цепь на принципиальной схеме, проложите провода в 3D и проверьте показания приборов без подключения к сети.**

**[Скачать](#загрузка)** · [Документация](book/src/SUMMARY.md) · [Быстрый старт](#быстрый-старт) · [Как помочь](CONTRIBUTING.md) · [Планы](ROADMAP.md) · [English](README.md)

[![Alpha](https://img.shields.io/badge/status-Alpha-4285F4)](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.18)
[![Build status](https://github.com/denterion/VoltSpace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/denterion/VoltSpace/actions/workflows/ci.yml)
[![GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-151D29)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-151D29)](Cargo.toml)
[![Windows x64](https://img.shields.io/badge/Windows-x64-151D29)](RELEASE_NOTES.md)
[![Linux experimental](https://img.shields.io/badge/Linux-experimental-151D29)](RELEASE_NOTES.md)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-23718A)](CONTRIBUTING.md)

![Цепь со светодиодом в 3D-редакторе, токи ветвей, свойства компонента и график измерений](docs/ui/studio-flow.png)

## Зачем нужен VoltSpace?

Инженерные знания должны быть доступны каждому. Студент может проследить путь тока от схемы до макета, преподаватель — поделиться опытом, инженер — сверить расчёт с решением вручную. Мы открыли код моделей и учебные материалы, чтобы каждый мог проверить допущения и адаптировать эксперимент для своих занятий.

## Возможности

**Проверено** относится к конкретным сценариям из [матрицы проверок](VERIFICATION.md). Для **экспериментальных** режимов важны [границы применимости](LIMITATIONS.md). **Планы** приведены ниже.

| Инструмент | В этой версии |
| --- | --- |
| [Редактор схем](docs/SCHEMATIC.md) | Проверено · Прокладка проводов, пересечения и узлы соединений. |
| [Рабочее пространство 3D](docs/3D.md) | Проверено · Перемещение и поворот деталей без изменения компоновки схемы. |
| [Расчёт цепей](docs/ANALYSIS.md) | Проверено · Узловые потенциалы в режиме DC, малосигнальный анализ AC и переходные процессы. |
| [Виртуальные измерительные приборы](docs/INSTRUMENTS.md) | Проверено · Измерение напряжения с учётом входного сопротивления прибора. |
| [Визуализация физических процессов](docs/VISUALIZATION.md) | Экспериментально · Пути тока, нагрев и сечения электромагнитного поля. |
| [Лабораторные работы](docs/LABORATORY.md) | Проверено · 20 работ на русском языке по три варианта в каждой. |
| [Открытый формат проектов](docs/VOLTSPACE.md) | Проверено · Сохранение и чтение файлов `.voltspace` с указанием версии формата. |
| [Автономная работа](book/src/start.md) | Примеры и справка доступны локально без регистрации. |

У части деталей есть только геометрия. Обмен данными со SPICE и KiCad ограничен. Перед принятием инженерных решений независимо проверяйте результаты.

## Галерея

| Схема и компоновка | Переходный процесс в RLC-цепи |
| --- | --- |
| ![Делитель напряжения в связанных проекциях 2D и 3D](docs/ui/split.png) | ![Затухающие колебания напряжения на конденсаторе](docs/ui/alpha-rlc.png) |
| **Осциллограф** | **Тепловой эксперимент** |
| ![Четыре сигнала на экране виртуального осциллографа](docs/ui/bench.png) | ![Температуры резисторов на плате и кривая нагрева](docs/ui/thermal.png) |

[Другие снимки](docs/ui) · [Руководство на русском](docs/GUIDE.ru.md) · [Дизайн интерфейса](DESIGN.md)

## Загрузка

**[VoltSpace Windows 0.1.0-alpha.18](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.18)** · [SHA256SUMS](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.18/SHA256SUMS) · [Установка и проверка платформ](RELEASE_NOTES.md)

- **Windows x64 · 0.1.0-alpha.18** · [Переносной ZIP](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.18/VoltSpace-0.1.0-alpha.18-windows-x64-portable.zip) / [Установщик](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.18/VoltSpace-0.1.0-alpha.18-windows-x64-setup.exe). Vulkan или DirectX 12. Без цифровой подписи. Распакуйте в доступную для записи папку и запустите `VoltSpace.exe` или установите в пустой каталог.
- **Linux x86-64 · 0.1.0-alpha.1 (экспериментально)** · [SHA256SUMS](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/SHA256SUMS) · [tar.gz](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/VoltSpace-0.1.0-alpha.1-linux-x64.tar.gz) / [AppImage](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/VoltSpace-0.1.0-alpha.1-linux-x64.AppImage). glibc ≥ 2.35, X11/XWayland, libxkbcommon-x11, Vulkan. После распаковки tar.gz запустите `./voltspace`. На Linux ещё не проверены физические видеокарты и монтирование через FUSE.

Сверьте хеш файла с SHA256SUMS командой `Get-FileHash` в PowerShell или `sha256sum` в Linux. Перед удалением программы сохраните изменённые примеры вне папки установки. Локальная справка находится в `manual/index.html`.

## Быстрый старт

**Восстановление.** Поиск аварийных снимков выполняется в фоне. Выберите **Файл → Восстановление → Обновить список**, чтобы увидеть до 64 последних снимков. Самые свежие показаны первыми.

**Первое измерение.** В Alpha 18 для Windows повторить опыт можно через **Справка → Вводный инструктаж**. В редакторе откройте делитель напряжения. При питании 9 В и сопротивлениях 1 и 2 кОм на выходе OUT должно быть 6 В. Задайте R2 значение 1 кОм, примените изменение и повторите расчёт DC. Напряжение упало до 4,5 В? Попробуйте [восемь примеров](assets/examples/alpha) с [инструкциями](book/src/labs.md).

**Из исходного кода.** Сначала установите [Rust и системные зависимости](CONTRIBUTING.md#setup).

```sh
git clone https://github.com/denterion/VoltSpace.git
cd VoltSpace
cargo run --locked -p voltspace-app
```

## Архитектура

Редактор на Rust использует egui для интерфейса и Bevy с wgpu для отрисовки. Обе проекции используют один проект. Собственный численный решатель работает без окна и использует модифицированный метод узловых потенциалов с точностью f64. Стрелки показывают основные зависимости пакетов.

```mermaid
flowchart TD
    app --> editor
    editor --> render["render · 2D / 3D"]
    editor --> api
    api --> project
    editor --> solver
    project --> circuit
    solver --> circuit
```

[Руководство разработчика](book/src/develop.md) · [Карта пакетов](ARCHITECTURE.md) · [Замеры производительности](PERFORMANCE.md)

## Планы

**Альфа 3 для Windows** добавляет предпросмотр проводов и обход компонентов. Улучшены расчёт RMS и измерения курсорами осциллографа. Частотомер предупреждает о нестабильном периоде. **В ближайших планах** проверка на чистой виртуальной машине Windows при разных масштабах экрана и сборка Linux с обновлённым каталогом. Долгосрочная цель — проверять больше моделей компонентов и тепловых профилей по результатам измерений.

[План развития](ROADMAP.md) · [Известные проблемы](KNOWN_ISSUES.md) · [История изменений](CHANGELOG.md)

## Помогите развивать VoltSpace

Приглашаем разработчиков Rust, электротехников, исследователей численных методов, 3D-художников, технических писателей, преподавателей, переводчиков и тестировщиков. Начать можно с пояснения к уроку или воспроизводимого измерения.

[Как участвовать](CONTRIBUTING.md) · [Сообщество](docs/COMMUNITY.md) · [Issues](https://github.com/denterion/VoltSpace/issues) · [Pull requests](https://github.com/denterion/VoltSpace/pulls) · [Good first issues](https://github.com/denterion/VoltSpace/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) · [Идеи задач](docs/COMMUNITY_TASKS.md) · [Справка](book/src/SUMMARY.md)

## Лицензия

Код и оригинальная графика — [GPL-3.0-only](LICENSE). VoltSpace Laboratory — [CC BY 4.0](THIRD_PARTY_NOTICES.md). [Безопасность](SECURITY.md) · [Правила общения](CODE_OF_CONDUCT.md)

---

> Инженерное ПО должно быть доступным.
>
> Знаниями стоит делиться.
>
> У каждого должна быть возможность учиться, создавать и помогать проекту.
