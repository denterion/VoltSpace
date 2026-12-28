# Contributing to VoltSpace

English and Russian are both welcome. Start with a documentation fix, translation, small circuit or a regression test. Read the [developer guide](book/src/develop.md) and [crate map](book/src/architecture.md). Fork the repository, create a topic branch and describe one change per pull request. Never attach a private project to a public issue.

1. Reproduce the issue on the current main branch. Include a small synthetic example, platform and version.
2. Write a failing test. For a solver change state the reference equation, units, sign convention and error tolerance. For UI work check both languages, narrow windows and reopening a saved project.
3. Keep the two localization files synchronized. Include original sources and redistribution terms for assets. Update Cargo.lock and the dependency inventory for dependency changes.
4. Run formatting, Clippy, tests and a build as listed in the developer guide. List skipped checks and remaining limitations in the PR.

Code contributions are under GPL-3.0-only. Original laboratory teaching materials use CC BY 4.0. Follow the [community rules](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md).

## Как участвовать

Опишите воспроизводимый сценарий, версию ОС, Rust и при необходимости видеодрайвер. Для численной ошибки приложите минимальную обезличенную схему, единицы, ожидаемый результат и допустимую погрешность.

1. Создайте ветку и проверьте границы пакетов в [архитектуре](ARCHITECTURE.md).
2. Добавьте тест, который воспроизводит проблему. Для электрических моделей проверяйте аналитический ответ, направления токов и баланс мощности.
3. Обновляйте оба словаря, примеры и описание формата при изменении соответствующего контракта. Указывайте происхождение и лицензию новых ресурсов.
4. Выполните четыре проверки из [README](README.md). Для интерфейса проверьте обе проекции, языки, минимальный размер окна и чтение файла после перезапуска.
5. В описании изменения укажите ограничения и фактически выполненные проверки. Изменения зависимостей сопровождайте Cargo.lock и актуальной инвентаризацией.

Вклад принимается по GPL-3.0-only. Соблюдайте [правила общения](CODE_OF_CONDUCT.md).
