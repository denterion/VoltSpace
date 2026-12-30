//! Timed captions and pointer over actual desktop captures. Retain one GPU texture.
use super::*;
use std::sync::LazyLock;
type Cue = (usize, [f32; 4], String, String);
static CUES: LazyLock<Vec<Cue>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/lessons/intro.json"))
        .expect("embedded tutorial")
});
const STEP: f32 = 5.;
pub(super) struct Tutorial {
    seconds: f32,
    playing: bool,
    texture: Option<(usize, TextureHandle)>,
}
impl Tutorial {
    pub fn new() -> Self {
        Self {
            seconds: 0.,
            playing: true,
            texture: None,
        }
    }
    pub fn show(&mut self, ui: &mut Ui, en: bool) -> bool {
        let tr = |ru, eng| if en { eng } else { ru };
        let end = STEP * CUES.len() as f32;
        if self.playing {
            self.seconds = (self.seconds + ui.input(|i| i.stable_dt)).min(end);
            self.playing = self.seconds < end;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(32));
        }
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.playing {
                    tr("Пауза", "Pause")
                } else {
                    tr("Смотреть", "Play")
                })
                .clicked()
            {
                if self.seconds >= end {
                    self.seconds = 0.;
                }
                self.playing = !self.playing;
            }
            if ui.button(tr("Назад", "Back")).clicked() {
                self.seconds = (((self.seconds / STEP).floor().min(CUES.len() as f32 - 1.)) - 1.)
                    .max(0.)
                    * STEP;
            }
            if ui.button(tr("Далее", "Next")).clicked() {
                self.seconds = (((self.seconds / STEP).floor() + 1.) * STEP).min(end - STEP);
            }
            ui.add(Slider::new(&mut self.seconds, 0.0..=end).show_value(false));
            ui.monospace(format!(
                "{:02}:{:02}",
                self.seconds as u32 / 60,
                self.seconds as u32 % 60
            ));
            close = ui.button(tr("Закрыть", "Close")).clicked();
        });
        let index = ((self.seconds / STEP) as usize).min(CUES.len() - 1);
        let (frame, [x, y, w, h], ru, eng) = &CUES[index];
        ui.label(format!("{}/{}   {}", index + 1, CUES.len(), tr(ru, eng)));
        if self.texture.as_ref().is_none_or(|(i, _)| i != frame) {
            let Some(img) = voltspace_render::export::lesson_frame(*frame) else {
                ui.label(tr("Ошибка кадра", "Frame unavailable"));
                return close;
            };
            self.texture = Some((
                *frame,
                ui.ctx().load_texture("lesson", img, TextureOptions::LINEAR),
            ));
        }
        let scale = (ui.available_width() / 560.)
            .min(ui.available_height() / 315.)
            .max(0.);
        let (r, _) = ui.allocate_exact_size(vec2(560., 315.) * scale, Sense::hover());
        let paint = ui.painter_at(r);
        paint.image(
            self.texture.as_ref().unwrap().1.id(),
            r,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        let focus = Rect::from_min_size(r.min + vec2(*x, *y) * scale, vec2(*w, *h) * scale);
        paint.rect_stroke(
            focus,
            0,
            Stroke::new(2., Color32::from_rgb(89, 229, 196)),
            StrokeKind::Inside,
        );
        let at = r.min.lerp(
            focus.center(),
            ((self.seconds - index as f32 * STEP) / 1.2).min(1.),
        );
        paint.add(Shape::convex_polygon(
            vec![at, at + vec2(1., 19.), at + vec2(14., 12.)],
            Color32::WHITE,
            Stroke::new(1., Color32::BLACK),
        ));
        close
    }
}
#[test]
fn tutorial_frames_and_captions() {
    assert_eq!(CUES.len(), 19);
    for i in 0..8 {
        let frame = voltspace_render::export::lesson_frame(i).unwrap();
        assert_eq!(frame.width() * 9, frame.height() * 16);
        assert!(CUES.iter().any(|c| c.0 == i));
    }
    for (i, [x, y, w, h], ru, en) in CUES.iter() {
        assert!(*i < 8 && !ru.is_empty() && !en.is_empty() && x + w <= 560. && y + h <= 315.);
    }
}
