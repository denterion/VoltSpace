//! Both document formats render the same replayed series and schematic.
use super::*;
use std::fmt::Write as _;
use voltspace_labs::school::Workbook;
fn escaped(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn page() -> String {
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="1240" height="1754" viewBox="0 0 1240 1754" font-family="Hack, monospace" fill="#17283c"><rect width="1240" height="1754" fill="white"/><rect x="68" y="58" width="20" height="26" fill="#008878"/><text x="106" y="81" font-size="26">VoltSpace Laboratory</text><path d="M68 109 H1172" stroke="#90a5b7"/>"##.into()
}
fn line(out: &mut String, x: i32, y: i32, size: i32, s: &str) {
    write!(
        out,
        r#"<text x="{x}" y="{y}" font-size="{size}">{}</text>"#,
        escaped(s)
    )
    .unwrap();
}
fn wrap(out: &mut String, y: &mut i32, s: &str) {
    let normalized = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for row in normalized.lines() {
        for chunk in row.chars().collect::<Vec<_>>().chunks(82) {
            line(out, 70, *y, 21, &chunk.iter().collect::<String>());
            *y += 29
        }
    }
}
pub(super) fn export(w: &Workbook, format: &str) -> VsResult<Vec<u8>> {
    let series = w.replay()?;
    let t = &w.task;
    if format == "csv" {
        return Ok(series.csv(t).into_bytes());
    }
    let mut first = page();
    let col = t.columns();
    line(
        &mut first,
        818,
        81,
        22,
        &format!("№ {:02}   Вариант {}", t.lesson, t.variant),
    );
    line(&mut first, 70, 169, 30, &t.title);
    line(
        &mut first,
        70,
        214,
        21,
        &format!("Участник   {}", w.student),
    );
    let mut y = 262;
    for d in &w.project.circuit.components {
        let spec = voltspace_components::spec(d);
        line(
            &mut first,
            70,
            y,
            20,
            &format!(
                "{}   {}    {} {}",
                d.name,
                spec.id,
                d.parameter.value_si,
                voltspace_components::unit(d.definition)
            ),
        );
        y += 26;
    }
    line(
        &mut first,
        70,
        456,
        24,
        &format!("{}  /  {}", col[1], col[0]),
    );
    let pts = super::school::points(
        &series,
        1,
        Rect::from_min_max(pos2(245., 496.), pos2(1130., 736.)),
    );
    write!(first,r##"<path d="M245 496 V736 H1130" stroke="#8398aa" stroke-width="2" fill="none"/><polyline fill="none" stroke="#008878" stroke-width="4" points="{}"/>"##,pts.iter().map(|p|format!("{},{} ",p.x,p.y)).collect::<String>()).unwrap();
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for (p, r) in pts.iter().zip(&series.rows) {
        lo = lo.min(r[1]);
        hi = hi.max(r[1]);
        write!(
            first,
            r##"<circle cx="{}" cy="{}" r="5" fill="#008878"/>"##,
            p.x, p.y
        )
        .unwrap()
    }
    for (x, y, v) in [
        (70, 505, hi),
        (70, 737, lo),
        (245, 776, series.rows[0][0]),
        (975, 776, series.rows.last().unwrap()[0]),
    ] {
        line(&mut first, x, y, 19, &format!("{v:.5}"))
    }
    first.push_str(r##"<rect x="68" y="822" width="1104" height="48" fill="#dfeff0"/>"##);
    for (j, h) in col.iter().enumerate() {
        line(&mut first, 86 + j as i32 * 270, 854, 21, h)
    }
    for (i, row) in series.rows.iter().enumerate() {
        let y = 910 + 34 * i as i32;
        for (j, v) in row.iter().enumerate() {
            line(&mut first, 86 + j as i32 * 270, y, 21, &format!("{v:.7}"))
        }
    }
    line(
        &mut first,
        70,
        1660,
        19,
        "VoltSpace • Результаты моделирования • СИ / единицы в заголовке",
    );
    first.push_str("</svg>");
    let mut second = page();
    line(&mut second, 70, 168, 26, "Проверка расчётов");
    let grade = series.grade(w);
    for (i, index) in series.targets().iter().enumerate() {
        line(
            &mut second,
            70,
            216 + i as i32 * 35,
            21,
            &format!(
                "{} = {:.5}   {} = {:.7}   Ответ {}   {}",
                col[0],
                series.rows[*index][0],
                col[1],
                series.rows[*index][1],
                w.predictions[i],
                if grade[i] { "OK" } else { "—" }
            ),
        );
    }
    line(
        &mut second,
        70,
        340,
        20,
        &format!(
            "Допуск  {} + {} × |y|     Топология OK",
            t.absolute, t.relative
        ),
    );
    if w.snapshot {
        line(&mut second, 70, 402, 24, "Схема опыта");
        let svg = voltspace_render::export::svg(&w.project)?;
        let view = svg
            .split_once("viewBox=")
            .ok_or(Error::Invalid("SVG bounds"))?
            .1;
        write!(
            second,
            r#"<svg x="68" y="425" width="1104" height="540" viewBox={view}"#
        )
        .unwrap();
    }
    let mut y = 1020;
    wrap(&mut second, &mut y, &t.question);
    y += 20;
    line(&mut second, 70, y, 22, "Ответ и выводы участника");
    y += 38;
    wrap(&mut second, &mut y, &w.answer);
    line(
        &mut second,
        70,
        1680,
        18,
        "VoltSpace Laboratory   •   CC BY 4.0   •   Учебные материалы",
    );
    second.push_str("</svg>");
    let pages = [first, second];
    match format{
 "pdf"=>voltspace_render::export::pdf_pages(&pages),
 "html"=>Ok(format!("<!doctype html><html lang=ru><meta charset=utf-8><title>{}</title><style>body{{margin:0;background:#dae1e6}}body>svg{{display:block;width:min(100%,850px);height:auto;margin:14px auto}}@media print{{body>svg{{width:100%;margin:0;break-after:page}}}}</style><body>{}</body></html>",escaped(&t.title),pages.concat()).into_bytes()),
 _=>Err(Error::Invalid("report format"))
 }
}
