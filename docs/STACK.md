# Стек и лицензии

Проверка 26 декабря 2026 года по стабильным версиям без признака yanked в индексе crates.io, манифестам выпущенных пакетов, Cargo.lock и cargo metadata. Использован Rust 1.101.0, edition 2024. В корневом Cargo.toml зафиксированы прямые версии, Cargo.lock фиксирует транзитивные пакеты и контрольные суммы. Все внешние зависимости получены из crates.io.

| Пакет | Стабильная версия на момент проверки | В сборке | Лицензия пакета |
| --- | --- | --- | --- |
| bevy | 0.20.1 | 0.20.1 | MIT OR Apache-2.0 |
| bevy_egui | 0.43.2 | 0.43.2 | MIT |
| egui | 0.38.1 | 0.36.2 | MIT OR Apache-2.0 |
| wgpu | 31.0.1 | 30.0.2 | MIT OR Apache-2.0 |
| nalgebra | 0.35.0 | 0.35.0 | Apache-2.0 |
| faer | 0.24.4 | 0.24.4 | MIT |
| rayon | 1.12.0 | 1.12.0 | MIT OR Apache-2.0 |
| serde | 1.0.230 | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | 1.0.157 | MIT OR Apache-2.0 |
| tracing | 0.1.45 | 0.1.45 | MIT |
| gltf | 1.4.1 | 1.4.1 | MIT OR Apache-2.0 |
| uuid | 1.30.0 | 1.30.0 | Apache-2.0 OR MIT |
| thiserror | 2.0.24 | 2.0.24 | MIT OR Apache-2.0 |

[bevy_egui 0.43.2](https://docs.rs/crate/bevy_egui/0.43.2/source/Cargo.toml) требует Bevy 0.20, egui 0.36 и wgpu-types 30. [bevy_render 0.20.1](https://docs.rs/crate/bevy_render/0.20.1/source/Cargo.toml) требует wgpu 30. UI получает egui через реэкспорт bevy_egui. В графе присутствует по одной версии egui и wgpu. glTF 2.0 используется как формат модели, WGSL как язык фрагментного шейдера сетки.

В solver также закреплена num-complex 0.4.6 (MIT OR Apache-2.0) из существующего lock-файла для комплексных значений f64. Внешний ngspice поставляется отдельно.

Для примера `ui_capture` используется dev-зависимость `png` 0.18.1 (MIT OR Apache-2.0) из существующего Cargo.lock. Редактор сериализует настройки через общие версии serde и serde_json.

[Инвентаризация зависимостей](DEPENDENCIES.md) охватывает 447 сочетаний пакета и версии для Windows GNU и Linux GNU, включая инструменты сборки и тестов. Это проверка заявленных лицензий. Отдельно учитывайте Ubuntu Font Licence, SIL OFL и MIT для шрифтов epaint_default_fonts. У альтернатив Apache-2.0 OR GPL-2.0-only доступна Apache-2.0. Перед распространением бинарного пакета следует отдельно сверить состав конкретной сборки, включить требуемые уведомления, тексты лицензий и обеспечить доступ к соответствующим исходникам. Состав Alpha описан в [уведомлениях](../THIRD_PARTY_NOTICES.md).

Авторские ресурсы проекта — знак VoltSpace, геометрия осевого резистора, шейдер, словари и пример схемы — распространяются вместе с проектом по [GPL версии 3](../LICENSE).

## Экспорт листа

В crates/voltspace-render/Cargo.toml закреплены resvg 0.51.0 (Apache-2.0 OR MIT, функция fontdb) и epaint_default_fonts 0.36.2 ((MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0). Лицензии сверены с манифестами пакетов. Для растеризации используется Hack из набора egui. Входом resvg служит SVG, созданный самим приложением.
