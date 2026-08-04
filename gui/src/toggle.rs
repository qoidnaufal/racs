use egui::*;
use crate::colors::*;

#[derive(Clone, Copy)]
pub enum LabelPosition {
    Top,
    Bottom,
    Left,
    Right
}

impl LabelPosition {
    fn get_pos(self, rect: &Rect) -> Pos2 {
        match self {
            LabelPosition::Top => Vec2::new(rect.center().x, rect.min.y - 12.0).to_pos2(),
            LabelPosition::Bottom => Vec2::new(rect.center().x, rect.max.y + 12.0).to_pos2(),
            LabelPosition::Left => Vec2::new(rect.min.x - 12.0, rect.center().y).to_pos2(),
            LabelPosition::Right => Vec2::new(rect.max.x + 12.0, rect.center().y).to_pos2(),
        }
    }

    fn get_alignment(self) -> Align2 {
        match self {
            LabelPosition::Top => Align2::CENTER_BOTTOM,
            LabelPosition::Bottom => Align2::CENTER_TOP,
            LabelPosition::Left => Align2::RIGHT_CENTER,
            LabelPosition::Right => Align2::LEFT_CENTER,
        }
    }
}

pub fn toggle<'a>(
    active: &'a mut bool,
    label: &'a str,
    label_position: LabelPosition,
    active_color: Color32,
    active_stroke: Color32
) -> impl Widget + 'a {
    move |ui: &mut Ui| toggle_ui(ui, active, label, label_position, active_color, active_stroke)
}

fn toggle_ui(
    ui: &mut Ui,
    on: &mut bool,
    label: &str,
    label_position: LabelPosition,
    active_color: Color32,
    active_stroke: Color32,
) -> Response {
    let desired_size = ui.spacing().interact_size.y * vec2(2.0, 1.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, "")
    });

    if ui.is_rect_visible(rect) {
        let fill = if *on { active_color } else { GRAY };
        let stroke = if *on { active_stroke } else { GRAY2 };

        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let visuals = ui.style().interact_selectable(&response, *on);
        let rect = rect.expand(visuals.expansion);
        let radius = 0.5 * rect.height();

        ui.painter().rect(
            rect,
            radius,
            fill,
            Stroke::new(1f32, stroke),
            StrokeKind::Inside,
        );
        let circle_x = lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = pos2(circle_x, rect.center().y);
        ui.painter().circle(center, 0.75 * radius, fill, Stroke::new(1f32, stroke));
        ui.painter().text(
            label_position.get_pos(&rect),
            label_position.get_alignment(),
            label,
            FontId::proportional(12.0),
            FG1
        );
    }

    response
}
